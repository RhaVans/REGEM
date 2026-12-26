use serde_json::{json, Value};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const READ_CAP: u64 = 256 * 1024;
const EDIT_CAP: u64 = 1024 * 1024;
const OUT_CAP: usize = 64 * 1024;
const SEARCH_FILES_CAP: usize = 2000;
const SEARCH_FILE_CAP: u64 = 512 * 1024;

pub fn needs_approval(name: &str) -> bool {
    matches!(name, "edit" | "shell")
}

pub fn definitions() -> Value {
    json!([
        {"type":"function","function":{"name":"read","description":"Read a UTF-8 text file inside the project.","parameters":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}}},
        {"type":"function","function":{"name":"search","description":"Search text in files under the project. Returns path:line:text matches.","parameters":{"type":"object","properties":{"query":{"type":"string"},"path":{"type":"string"}},"required":["query"]}}},
        {"type":"function","function":{"name":"edit","description":"Replace one exact occurrence of old_text with new_text in a project file. Requires approval.","parameters":{"type":"object","properties":{"path":{"type":"string"},"old_text":{"type":"string"},"new_text":{"type":"string"}},"required":["path","old_text","new_text"]}}},
        {"type":"function","function":{"name":"shell","description":"Run a shell command string in the project root. Requires approval. Cancel kills the process group.","parameters":{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}}}
    ])
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn root_canon(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| normalize(root))
}

fn resolve(root: &Path, path: &str) -> Result<PathBuf, String> {
    let rc = root_canon(root);
    let cand = if Path::new(path).is_absolute() {
        normalize(Path::new(path))
    } else {
        normalize(&rc.join(path))
    };
    if cand == rc || cand.starts_with(&rc) {
        Ok(cand)
    } else {
        Err(format!("path escapes project root: {path}"))
    }
}

fn cap(s: &str) -> String {
    if s.len() <= OUT_CAP {
        s.to_string()
    } else {
        let mut end = OUT_CAP;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}...(truncated, {} bytes total)", &s[..end], s.len())
    }
}

fn arg_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}

pub fn run(
    name: &str,
    args: &Value,
    root: &Path,
    cancel: &AtomicBool,
    tmp_dir: &Path,
) -> (bool, String) {
    match name {
        "read" => {
            let Some(path) = arg_str(args, "path") else {
                return (false, "read needs string path".into());
            };
            let p = match resolve(root, path) {
                Ok(p) => p,
                Err(e) => return (false, e),
            };
            match std::fs::metadata(&p) {
                Ok(m) if m.len() > READ_CAP => {
                    return (false, format!("file too large: {} bytes (cap {READ_CAP})", m.len()))
                }
                Ok(_) => {}
                Err(e) => return (false, format!("stat {path}: {e}")),
            }
            match std::fs::read_to_string(&p) {
                Ok(s) => (true, cap(&s)),
                Err(e) => (false, format!("read {path}: {e}")),
            }
        }
        "search" => {
            let Some(query) = arg_str(args, "query") else {
                return (false, "search needs string query".into());
            };
            if query.is_empty() {
                return (false, "search query must not be empty".into());
            }
            let sub = arg_str(args, "path").unwrap_or(".");
            let start = match resolve(root, sub) {
                Ok(p) => p,
                Err(e) => return (false, e),
            };
            let search_root = root_canon(root);
            let skip = ["target", ".git", "node_modules", ".gradle", "build"];
            let mut stack: Vec<PathBuf> = vec![start];
            let mut visited = 0usize;
            let mut hits: Vec<String> = Vec::new();
            while let Some(dir) = stack.pop() {
                if cancel.load(Ordering::SeqCst) {
                    return (false, "cancelled by user".into());
                }
                let rd = match std::fs::read_dir(&dir) {
                    Ok(r) => r,
                    Err(_) => continue,
                };
                let mut entries: Vec<_> = rd.flatten().collect();
                entries.sort_by_key(|e| e.file_name());
                for ent in entries {
                    let name = ent.file_name().to_string_lossy().to_string();
                    let path = ent.path();
                    if ent.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                        if !skip.contains(&name.as_str()) {
                            stack.push(path);
                        }
                        continue;
                    }
                    visited += 1;
                    if visited > SEARCH_FILES_CAP {
                        break;
                    }
                    let Ok(meta) = ent.metadata() else { continue };
                    if meta.len() > SEARCH_FILE_CAP {
                        continue;
                    }
                    let Ok(bytes) = std::fs::read(&path) else { continue };
                    if bytes[..bytes.len().min(8192)].contains(&0) {
                        continue;
                    }
                    let Ok(text) = String::from_utf8(bytes) else { continue };
                    let rel = path.strip_prefix(&search_root).unwrap_or(&path).display();
                    for (i, line) in text.lines().enumerate() {
                        if line.contains(query) {
                            hits.push(format!("{rel}:{}: {}", i + 1, line.trim()));
                            if hits.join("\n").len() > OUT_CAP {
                                return (true, cap(&format!("{}...(truncated)", hits.join("\n"))));
                            }
                        }
                    }
                }
                if visited > SEARCH_FILES_CAP {
                    break;
                }
            }
            if hits.is_empty() {
                (true, "no matches".into())
            } else {
                (true, cap(&hits.join("\n")))
            }
        }
        "edit" => {
            let (Some(path), Some(old_text), Some(new_text)) = (
                arg_str(args, "path"),
                arg_str(args, "old_text"),
                arg_str(args, "new_text"),
            ) else {
                return (false, "edit needs string path, old_text and new_text".into());
            };
            if old_text.is_empty() {
                return (false, "edit old_text must not be empty".into());
            }
            let p = match resolve(root, path) {
                Ok(p) => p,
                Err(e) => return (false, e),
            };
            match std::fs::metadata(&p) {
                Ok(m) if m.len() > EDIT_CAP => {
                    return (false, format!("file too large: {} bytes (cap {EDIT_CAP})", m.len()))
                }
                Ok(_) => {}
                Err(e) => return (false, format!("stat {path}: {e}")),
            }
            let text = match std::fs::read_to_string(&p) {
                Ok(s) => s,
                Err(e) => return (false, format!("read {path}: {e}")),
            };
            let count = text.matches(old_text).count();
            if count != 1 {
                return (false, format!("edit needs exactly 1 occurrence of old_text, found {count}"));
            }
            let updated = text.replacen(old_text, new_text, 1);
            match std::fs::write(&p, updated) {
                Ok(()) => (true, format!("edited {path}")),
                Err(e) => (false, format!("write {path}: {e}")),
            }
        }
        "shell" => run_shell(args, root, cancel, tmp_dir),
        other => (false, format!("unknown tool: {other}")),
    }
}

#[cfg(unix)]
fn kill_process_group(pid: u32) {
    // SAFETY: pid comes from our own spawned child, just converted to i32.
    unsafe {
        libc::kill(-(pid as i32), libc::SIGKILL);
    }
}

#[cfg(not(unix))]
fn kill_process_group(_pid: u32) {}

fn run_shell(args: &Value, root: &Path, cancel: &AtomicBool, tmp_dir: &Path) -> (bool, String) {
    let Some(command) = arg_str(args, "command") else {
        return (false, "shell needs string command".into());
    };
    if let Err(e) = std::fs::create_dir_all(tmp_dir) {
        return (false, format!("create temp dir: {e}"));
    }
    let out_path = tmp_dir.join(".shell-output");
    let out_file = match std::fs::File::create(&out_path) {
        Ok(f) => f,
        Err(e) => return (false, format!("create shell output: {e}")),
    };
    let err_file = match out_file.try_clone() {
        Ok(f) => f,
        Err(e) => return (false, format!("clone shell output: {e}")),
    };
    let sh = if Path::new("/system/bin/sh").exists() {
        "/system/bin/sh"
    } else {
        "sh"
    };
    let mut cmd = Command::new(sh);
    cmd.arg("-c")
        .arg(command)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::from(out_file))
        .stderr(Stdio::from(err_file));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (false, format!("spawn shell: {e}")),
    };
    let pid = child.id();
    loop {
        if cancel.load(Ordering::SeqCst) {
            kill_process_group(pid);
            let _ = child.wait();
            let _ = std::fs::remove_file(&out_path);
            return (false, "cancelled by user".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut text = String::new();
                if let Ok(mut f) = std::fs::File::open(&out_path) {
                    let _ = f.read_to_string(&mut text);
                }
                let _ = std::fs::remove_file(&out_path);
                let code = status
                    .code()
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "signal".into());
                return (status.success(), cap(&format!("exit={code}\n{text}")));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => {
                let _ = std::fs::remove_file(&out_path);
                return (false, format!("wait shell: {e}"));
            }
        }
    }
}
