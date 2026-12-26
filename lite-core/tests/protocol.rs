use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn sse_response(chunks: &[Value]) -> Vec<u8> {
    let mut body = String::new();
    for c in chunks {
        body.push_str(&format!("data: {}\n\n", serde_json::to_string(c).unwrap()));
    }
    body.push_str("data: [DONE]\n\n");
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
    .into_bytes()
}

fn text_chunk(text: &str) -> Value {
    json!({"choices":[{"delta":{"content":text}}]})
}

fn reasoning_chunk() -> Value {
    json!({"choices":[{"delta":{"reasoning_content":"kept reasoning"}}]})
}

fn usage_chunk() -> Value {
    json!({"choices":[],"usage":{"prompt_tokens":10,"completion_tokens":5,"total_tokens":15}})
}

fn tool_chunk(id: &str, name: &str, arguments: &str) -> Value {
    json!({"choices":[{"delta":{"tool_calls":[{"index":0,"id":id,"function":{"name":name,"arguments":arguments}}]}}]})
}

fn tool_arg_chunk(arguments: &str) -> Value {
    json!({"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":arguments}}]}}]})
}

struct Mock {
    port: u16,
    handle: thread::JoinHandle<()>,
}

fn read_request(stream: &mut std::net::TcpStream) {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut content_len: usize = 0;
    let mut header_done = false;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if !header_done {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..pos]).to_string();
                        for line in head.lines() {
                            if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                                content_len = v.trim().parse().unwrap_or(0);
                            }
                        }
                        header_done = true;
                        if buf.len() >= pos + 4 + content_len {
                            break;
                        }
                    }
                } else if buf.len() >= content_len + buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0) + 4 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let _ = buf;
}

fn start_mock(responses: Vec<Vec<u8>>, delay: Option<(usize, Duration)>) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        for resp in &responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            read_request(&mut stream);
            if let Some((split, dur)) = delay {
                if split < resp.len() {
                    let _ = stream.write_all(&resp[..split]);
                    let _ = stream.flush();
                    thread::sleep(dur);
                    let _ = stream.write_all(&resp[split..]);
                } else {
                    let _ = stream.write_all(resp);
                }
            } else {
                let _ = stream.write_all(resp);
            }
            let _ = stream.flush();
        }
    });
    Mock { port, handle }
}

struct Driver {
    child: Child,
    stdin: std::process::ChildStdin,
    events: mpsc::Receiver<Value>,
    seen: Vec<Value>,
    dir: std::path::PathBuf,
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("antigem-lite-{}-{tag}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn spawn_bin(port: u16, dir: &std::path::Path) -> Driver {
    let mut child = Command::new(env!("CARGO_BIN_EXE_antigem-lite"))
        .args([
            "--base-url",
            &format!("http://127.0.0.1:{port}/v1"),
            "--model",
            "mock",
            "--root",
            &dir.to_string_lossy(),
            "--sessions",
            &dir.join("sessions").to_string_lossy(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel::<Value>();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if tx.send(v).is_err() {
                    break;
                }
            }
        }
    });
    Driver {
        child,
        stdin,
        events: rx,
        seen: Vec::new(),
        dir: dir.to_path_buf(),
    }
}

impl Driver {
    fn send(&mut self, v: Value) {
        writeln!(self.stdin, "{}", serde_json::to_string(&v).unwrap()).unwrap();
        self.stdin.flush().unwrap();
    }
    fn until(&mut self, pred: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(found) = self.seen.iter().rev().find(|v| pred(v)) {
                return found.clone();
            }
            let remain = deadline.saturating_duration_since(Instant::now());
            assert!(!remain.is_zero(), "timeout waiting for event, seen: {:?}", self.seen);
            match self.events.recv_timeout(remain) {
                Ok(v) => self.seen.push(v),
                Err(e) => panic!("event channel: {e}, seen: {:?}", self.seen),
            }
        }
    }
    fn ty(name: &str) -> impl Fn(&Value) -> bool {
        let name = name.to_string();
        move |v: &Value| v.get("type").and_then(|e| e.as_str()) == Some(name.as_str())
    }
    fn finish(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn prompt_read_search_edit_shell_and_approvals() {
    let dir = temp_dir("main");
    std::fs::write(dir.join("hello.txt"), "hello lite\nsecond line\n").unwrap();
    let edit_args = serde_json::to_string(&json!({"path":"hello.txt","old_text":"second","new_text":"edited"})).unwrap();
    let deny_args = serde_json::to_string(&json!({"path":"hello.txt","old_text":"edited","new_text":"nope"})).unwrap();
    let shell_args = serde_json::to_string(&json!({"command":"echo shell-ok"})).unwrap();
    let read_args = "{\"path\":\"hello.txt\"}";
    let search_args = "{\"query\":\"second\"}";
    let responses = vec![
        sse_response(&[reasoning_chunk(), tool_chunk("call_read", "read", "{\"path\""), tool_arg_chunk(":\"hello.txt\"}"), usage_chunk()]),
        sse_response(&[text_chunk("read done"), usage_chunk()]),
        sse_response(&[tool_chunk("call_search", "search", search_args)]),
        sse_response(&[text_chunk("search done")]),
        sse_response(&[tool_chunk("call_edit", "edit", &edit_args)]),
        sse_response(&[text_chunk("edit done")]),
        sse_response(&[tool_chunk("call_deny", "edit", &deny_args)]),
        sse_response(&[text_chunk("deny done")]),
        sse_response(&[tool_chunk("call_shell", "shell", &shell_args)]),
        sse_response(&[text_chunk("shell done")]),
    ];
    let _ = read_args;
    let mock = start_mock(responses, None);
    let mut d = spawn_bin(mock.port, &dir);

    d.send(json!({"type":"prompt","id":"t1","session":"s1","text":"read hello"}));
    let req = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_request") && v["tool"] == "read");
    assert_eq!(req["needs_approval"], false);
    let tr = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_result") && v["call_id"] == "call_read");
    assert_eq!(tr["ok"], true);
    assert!(tr["output"].as_str().unwrap().contains("hello lite"), "{tr}");
    let done = d.until(Driver::ty("done"));
    assert_eq!(done["id"], "t1");
    assert!(done["tokens"].as_u64().unwrap() >= 15, "{done}");

    let session_file = dir.join("sessions/s1.jsonl");
    let after_t1 = std::fs::read_to_string(&session_file).unwrap();
    assert!(after_t1.contains("kept reasoning"), "reasoning_content must be preserved: {after_t1}");
    let lines_t1 = after_t1.lines().count();

    d.send(json!({"type":"prompt","id":"t2","session":"s1","text":"find second"}));
    let trs = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_result") && v["call_id"] == "call_search");
    assert!(trs["output"].as_str().unwrap().contains("hello.txt:2"), "{trs}");
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("done") && v["id"] == "t2");

    d.send(json!({"type":"prompt","id":"t3","session":"s1","text":"edit hello"}));
    let appr = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_request") && v["call_id"] == "call_edit");
    assert_eq!(appr["tool"], "edit");
    assert_eq!(appr["needs_approval"], true);
    d.send(json!({"type":"approve","call_id":"call_edit","ok":true}));
    let tr2 = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_result") && v["call_id"] == "call_edit");
    assert_eq!(tr2["ok"], true, "{tr2}");
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("done") && v["id"] == "t3");
    assert!(std::fs::read_to_string(dir.join("hello.txt")).unwrap().contains("edited line"));

    d.send(json!({"type":"prompt","id":"t4","session":"s1","text":"edit denied"}));
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_request") && v["call_id"] == "call_deny");
    d.send(json!({"type":"approve","call_id":"call_deny","ok":false}));
    let tr3 = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_result") && v["call_id"] == "call_deny");
    assert_eq!(tr3["ok"], false, "{tr3}");
    assert!(tr3["output"].as_str().unwrap().contains("denied"));
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("done") && v["id"] == "t4");
    assert!(!std::fs::read_to_string(dir.join("hello.txt")).unwrap().contains("nope"));

    d.send(json!({"type":"prompt","id":"t5","session":"s1","text":"run echo"}));
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_request") && v["call_id"] == "call_shell");
    d.send(json!({"type":"approve","call_id":"call_shell","ok":true}));
    let tr4 = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_result") && v["call_id"] == "call_shell");
    assert_eq!(tr4["ok"], true, "{tr4}");
    assert!(tr4["output"].as_str().unwrap().contains("shell-ok"), "{tr4}");
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("done") && v["id"] == "t5");

    let after_all = std::fs::read_to_string(&session_file).unwrap();
    assert!(after_all.lines().count() > lines_t1, "session must append");
    assert!(after_all.starts_with(&after_t1), "session file must be append-only, prefix changed");

    d.finish();
    let _ = mock.handle.join();
}

#[test]
fn cancel_kills_shell_process_group() {
    let dir = temp_dir("shellcancel");
    let shell_args = serde_json::to_string(&json!({"command":"sleep 30; echo never"})).unwrap();
    let responses = vec![sse_response(&[tool_chunk("call_sleep", "shell", &shell_args)])];
    let mock = start_mock(responses, None);
    let mut d = spawn_bin(mock.port, &dir);
    let start = Instant::now();
    d.send(json!({"type":"prompt","id":"c1","session":"sc","text":"sleep"}));
    let _ = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("tool_request") && v["call_id"] == "call_sleep");
    d.send(json!({"type":"approve","call_id":"call_sleep","ok":true}));
    thread::sleep(Duration::from_millis(300));
    d.send(json!({"type":"cancel"}));
    let err = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("error") && v["id"] == "c1");
    assert!(err["message"].as_str().unwrap().contains("cancelled"), "{err}");
    assert!(start.elapsed() < Duration::from_secs(10), "cancel took too long: {:?}", start.elapsed());
    d.finish();
    let _ = mock.handle.join();
}

#[test]
fn stream_cancel() {
    let dir = temp_dir("cancel");
    let full = sse_response(&[text_chunk("partial"), text_chunk(" rest")]);
    let p = full.windows(7).position(|w| w == b"partial").unwrap();
    let split = full[p..].windows(2).position(|w| w == b"\n\n").unwrap() + p + 2;
    let mock = start_mock(vec![full], Some((split, Duration::from_millis(1500))));
    let mut d = spawn_bin(mock.port, &dir);
    d.send(json!({"type":"prompt","id":"c2","session":"sc","text":"slow answer"}));
    let tok = d.until(Driver::ty("delta"));
    assert!(tok["text"].as_str().unwrap().contains("partial"));
    d.send(json!({"type":"cancel"}));
    let err = d.until(|v| v.get("type").and_then(|e| e.as_str()) == Some("error") && v["id"] == "c2");
    assert!(err["message"].as_str().unwrap().contains("cancelled"), "{err}");
    d.finish();
    let _ = mock.handle.join();
}

#[test]
fn memtest_prints_pss() {
    let out = Command::new(env!("CARGO_BIN_EXE_antigem-lite"))
        .arg("memtest")
        .output()
        .unwrap();
    assert!(out.status.success(), "memtest failed: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("turns=100"), "{text}");
    let bytes: usize = text
        .lines()
        .find_map(|l| l.strip_prefix("context_json_bytes="))
        .and_then(|v| v.parse().ok())
        .expect("context_json_bytes line");
    assert!(bytes >= 4_000_000, "context bytes {bytes}");
    assert!(text.contains("pss_kb="), "{text}");
    assert!(text.contains("rss_kb="), "{text}");
}
