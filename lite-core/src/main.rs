mod llm;
mod memtest;
mod session;
mod tools;

use llm::Config;
use serde_json::{json, Value};
use session::Session;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

const PROTOCOL: u64 = 1;
const MAX_ROUNDS: usize = 8;
const SYSTEM_PROMPT: &str = "You are AntiGem Lite, a coding agent on the user's phone. Use tools for file and command work. Write and command tools need user approval, which the host requests separately.";

static APPROVAL_SEQ: AtomicU64 = AtomicU64::new(1);

struct Shared {
    decisions: Arc<Mutex<HashMap<String, bool>>>,
    cancel: Arc<AtomicBool>,
}

struct TurnReq {
    request_id: String,
    session_id: String,
    text: String,
}

fn emit(tx: &mpsc::Sender<Value>, v: Value) {
    let _ = tx.send(v);
}

fn finish_cancelled(
    sess: &mut Session,
    req: &TurnReq,
    shared: &Shared,
    partial: &str,
    tx: &mpsc::Sender<Value>,
) {
    let _ = sess.append(json!({"role":"assistant","content":partial,"cancelled":true}));
    emit(
        tx,
        json!({"event":"turn_cancelled","request_id":req.request_id,"session":req.session_id}),
    );
    shared.cancel.store(false, Ordering::SeqCst);
}

fn run_turn(
    cfg: Config,
    root: PathBuf,
    sessions_dir: PathBuf,
    req: TurnReq,
    shared: Shared,
    tx: mpsc::Sender<Value>,
) {
    emit(
        &tx,
        json!({"event":"turn_started","request_id":req.request_id,"session":req.session_id}),
    );
    let mut sess = match Session::open(&sessions_dir, &req.session_id) {
        Ok(s) => s,
        Err(e) => {
            emit(&tx, json!({"event":"error","code":"session_error","message":e,"request_id":req.request_id}));
            return;
        }
    };
    if let Err(e) = sess.append(json!({"role":"user","content":req.text})) {
        emit(&tx, json!({"event":"error","code":"session_error","message":e,"request_id":req.request_id}));
        return;
    }
    let mut messages: Vec<Value> = vec![json!({"role":"system","content":SYSTEM_PROMPT})];
    messages.extend(sess.messages());

    for _round in 0..MAX_ROUNDS {
        if shared.cancel.load(Ordering::SeqCst) {
            finish_cancelled(&mut sess, &req, &shared, "", &tx);
            return;
        }
        let mut partial = String::new();
        let stream = {
            let tx2 = tx.clone();
            let req2 = req.request_id.clone();
            llm::stream_chat(&cfg, &messages, &shared.cancel, &mut |text| {
                partial.push_str(text);
                emit(&tx2, json!({"event":"token","request_id":req2,"text":text}));
            })
        };
        let out = match stream {
            Ok(o) => o,
            Err(e) => {
                if e == "cancelled" || shared.cancel.load(Ordering::SeqCst) {
                    finish_cancelled(&mut sess, &req, &shared, &partial, &tx);
                } else {
                    emit(&tx, json!({"event":"error","code":"model_error","message":e,"request_id":req.request_id}));
                }
                return;
            }
        };
        if shared.cancel.load(Ordering::SeqCst) {
            finish_cancelled(&mut sess, &req, &shared, &out.content, &tx);
            return;
        }
        let tool_calls_json: Vec<Value> = out
            .tool_calls
            .iter()
            .map(|tc| {
                json!({"id":tc.id,"type":"function","function":{"name":tc.name,"arguments":tc.arguments}})
            })
            .collect();
        let mut assistant = json!({"role":"assistant","content":out.content});
        if !tool_calls_json.is_empty() {
            assistant["tool_calls"] = json!(tool_calls_json);
            if out.content.is_empty() {
                assistant["content"] = Value::Null;
            }
        }
        let _ = sess.append(assistant.clone());
        messages.push(assistant);
        if out.tool_calls.is_empty() {
            emit(&tx, json!({"event":"turn_done","request_id":req.request_id,"session":req.session_id,"content":out.content}));
            return;
        }
        for tc in &out.tool_calls {
            if shared.cancel.load(Ordering::SeqCst) {
                let _ = sess.append(json!({"role":"tool","tool_call_id":tc.id,"name":tc.name,"content":"cancelled by user"}));
                finish_cancelled(&mut sess, &req, &shared, "", &tx);
                return;
            }
            let args: Value = serde_json::from_str(&tc.arguments).unwrap_or_else(|_| json!({}));
            emit(&tx, json!({"event":"tool_call","request_id":req.request_id,"id":tc.id,"name":tc.name,"arguments":args}));
            let result: (bool, String) = if tools::needs_approval(&tc.name) {
                let aid = format!("appr-{}", APPROVAL_SEQ.fetch_add(1, Ordering::SeqCst));
                emit(&tx, json!({"event":"approval_requested","request_id":req.request_id,"id":aid,"tool":tc.name,"arguments":args}));
                let decision = loop {
                    if shared.cancel.load(Ordering::SeqCst) {
                        break None;
                    }
                    let found = {
                        let mut map = shared.decisions.lock().unwrap();
                        map.remove(&aid)
                    };
                    if let Some(d) = found {
                        break Some(d);
                    }
                    std::thread::sleep(Duration::from_millis(10));
                };
                match decision {
                    None => {
                        let _ = sess.append(json!({"role":"tool","tool_call_id":tc.id,"name":tc.name,"content":"cancelled by user"}));
                        finish_cancelled(&mut sess, &req, &shared, "", &tx);
                        return;
                    }
                    Some(false) => (false, "denied by user".to_string()),
                    Some(true) => tools::run(&tc.name, &args, &root),
                }
            } else {
                tools::run(&tc.name, &args, &root)
            };
            let _ = sess.append(json!({"role":"tool","tool_call_id":tc.id,"name":tc.name,"content":result.1.clone()}));
            emit(&tx, json!({"event":"tool_result","request_id":req.request_id,"id":tc.id,"name":tc.name,"ok":result.0,"output":result.1.clone()}));
            messages.push(json!({"role":"tool","tool_call_id":tc.id,"content":result.1}));
        }
    }
    emit(&tx, json!({"event":"error","code":"max_tool_rounds","message":"tool loop exceeded 8 rounds","request_id":req.request_id}));
}

struct Args {
    cfg: Config,
    root: PathBuf,
    sessions: PathBuf,
}

fn usage() -> ! {
    eprintln!("usage: antigem-lite [--base-url URL] [--model NAME] [--root DIR] [--sessions DIR]");
    eprintln!("       antigem-lite memtest");
    eprintln!("env: LITE_BASE_URL, LITE_MODEL, OPENAI_API_KEY");
    std::process::exit(2);
}

fn parse_args() -> Args {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(|s| s.as_str()) == Some("memtest") {
        std::process::exit(memtest::run());
    }
    let mut base_url = std::env::var("LITE_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:11434/v1".into());
    let mut model = std::env::var("LITE_MODEL").unwrap_or_else(|_| "mock".into());
    let mut api_key = std::env::var("OPENAI_API_KEY").unwrap_or_default();
    let mut root = PathBuf::from(".");
    let mut sessions = PathBuf::from("sessions");
    let mut i = 0;
    while i < argv.len() {
        let flag = argv[i].clone();
        let value = |i: &mut usize| -> String {
            *i += 1;
            argv.get(*i).cloned().unwrap_or_else(|| usage())
        };
        match flag.as_str() {
            "--base-url" => base_url = value(&mut i),
            "--model" => model = value(&mut i),
            "--api-key" => api_key = value(&mut i),
            "--root" => root = PathBuf::from(value(&mut i)),
            "--sessions" => sessions = PathBuf::from(value(&mut i)),
            "--help" | "-h" => {
                println!("antigem-lite. Protocol v1 over stdin/stdout NDJSON.");
                println!("flags: --base-url --model --api-key --root --sessions");
                println!("subcommand: memtest");
                std::process::exit(0);
            }
            _ => {
                eprintln!("unknown argument: {flag}");
                usage();
            }
        }
        i += 1;
    }
    Args {
        cfg: Config {
            base_url,
            model,
            api_key,
        },
        root,
        sessions,
    }
}

fn main() {
    let args = parse_args();
    let root = args.root.canonicalize().unwrap_or_else(|_| {
        eprintln!("root directory does not exist: {}", args.root.display());
        std::process::exit(2);
    });
    let shared = Shared {
        decisions: Arc::new(Mutex::new(HashMap::new())),
        cancel: Arc::new(AtomicBool::new(false)),
    };
    let (stdin_tx, stdin_rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in BufReader::new(stdin).lines() {
            match line {
                Ok(l) => {
                    if stdin_tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    let (event_tx, event_rx) = mpsc::channel::<Value>();
    let stdout = std::io::stdout();
    let mut worker: Option<std::thread::JoinHandle<()>> = None;
    let mut active_id: Option<String> = None;

    loop {
        let mut progressed = false;
        while let Ok(ev) = event_rx.try_recv() {
            progressed = true;
            let is_final = matches!(
                ev.get("event").and_then(|e| e.as_str()),
                Some("turn_done") | Some("turn_cancelled") | Some("error")
            );
            let ev_id = ev.get("request_id").and_then(|v| v.as_str()).map(|s| s.to_string());
            println!("{}", serde_json::to_string(&ev).unwrap());
            use std::io::Write;
            let _ = stdout.lock().flush();
            if is_final && ev_id == active_id {
                active_id = None;
                if let Some(h) = worker.take() {
                    let _ = h.join();
                }
            }
        }
        match stdin_rx.try_recv() {
            Ok(line) => {
                progressed = true;
                if line.trim().is_empty() {
                    continue;
                }
                let req: Value = match serde_json::from_str(&line) {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", json!({"event":"error","code":"bad_json","message":e.to_string()}));
                        continue;
                    }
                };
                match req.get("method").and_then(|m| m.as_str()) {
                    Some("hello") => {
                        println!(
                            "{}",
                            json!({"event":"hello","protocol":PROTOCOL,"tools":tools::NAMES})
                        );
                    }
                    Some("approve") => {
                        let aid = req.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let approved = req.get("approved").and_then(|v| v.as_bool()).unwrap_or(false);
                        shared
                            .decisions
                            .lock()
                            .unwrap()
                            .insert(aid.clone(), approved);
                        println!("{}", json!({"event":"approval_recorded","id":aid,"approved":approved}));
                    }
                    Some("cancel") => {
                        shared.cancel.store(true, Ordering::SeqCst);
                        println!("{}", json!({"event":"cancel_requested"}));
                    }
                    Some("turn") => {
                        let request_id = req
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("req-1")
                            .to_string();
                        if active_id.is_some() {
                            println!("{}", json!({"event":"error","code":"busy","message":"a turn is already active","request_id":request_id}));
                            continue;
                        }
                        let turn = TurnReq {
                            request_id: request_id.clone(),
                            session_id: req
                                .get("session")
                                .and_then(|v| v.as_str())
                                .unwrap_or("default")
                                .to_string(),
                            text: req.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        };
                        shared.cancel.store(false, Ordering::SeqCst);
                        let cfg = args.cfg.clone();
                        let root2 = root.clone();
                        let sessions2 = args.sessions.clone();
                        let shared2 = Shared {
                            decisions: shared.decisions.clone(),
                            cancel: shared.cancel.clone(),
                        };
                        let tx2 = event_tx.clone();
                        active_id = Some(request_id);
                        worker = Some(std::thread::spawn(move || {
                            run_turn(cfg, root2, sessions2, turn, shared2, tx2);
                        }));
                    }
                    other => {
                        println!(
                            "{}",
                            json!({"event":"error","code":"bad_method","message":format!("unknown method: {:?}", other)})
                        );
                    }
                }
                use std::io::Write;
                let _ = stdout.lock().flush();
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                if active_id.is_none() {
                    break;
                }
            }
        }
        if !progressed {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
