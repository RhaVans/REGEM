use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

pub const NAMES: [&str; 4] = ["read_file", "write_file", "list_dir", "run_command"];
pub const READ_CAP: u64 = 256 * 1024;
const OUT_CAP: usize = 64 * 1024;

pub fn needs_approval(name: &str) -> bool {
    matches!(name, "write_file" | "run_command")
}

pub fn definitions() -> Value {
    json!([
        {"type":"function","function":{"name":"read_file","description":"Read a UTF-8 text file inside the root.","parameters":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}}},
        {"type":"function","function":{"name":"write_file","description":"Write a UTF-8 text file inside the root. Requires user approval.","parameters":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]}}},
        {"type":"function","function":{"name":"list_dir","description":"List a directory inside the root.","parameters":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}}},
        {"type":"function","function":{"name":"run_command","description":"Run a command with argv (no shell) in the root. Requires user approval.","parameters":{"type":"object","properties":{"argv":{"type":"array","items":{"type":"string"}}},"required":["argv"]}}}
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
        Err(format!("path escapes root: {path}"))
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

pub fn run(name: &str, args: &Value, root: &Path) -> (bool, String) {
    match name {
        "read_file" => {
            let Some(path) = args.get("path").and_then(|v| v.as_str()) else {
                return (false, "read_file needs string path".into());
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
        "write_file" => {
            let (Some(path), Some(content)) = (
                args.get("path").and_then(|v| v.as_str()),
                args.get("content").and_then(|v| v.as_str()),
            ) else {
                return (false, "write_file needs string path and content".into());
            };
            let p = match resolve(root, path) {
                Ok(p) => p,
                Err(e) => return (false, e),
            };
            match p.parent() {
                Some(parent) if parent.is_dir() => {}
                _ => return (false, format!("parent directory does not exist for {path}")),
            }
            match std::fs::write(&p, content) {
                Ok(()) => (true, format!("wrote {} bytes to {path}", content.len())),
                Err(e) => (false, format!("write {path}: {e}")),
            }
        }
        "list_dir" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let p = match resolve(root, path) {
                Ok(p) => p,
                Err(e) => return (false, e),
            };
            match std::fs::read_dir(&p) {
                Ok(rd) => {
                    let mut names: Vec<String> = Vec::new();
                    for ent in rd.flatten() {
                        let name = ent.file_name().to_string_lossy().to_string();
                        let kind = ent
                            .file_type()
                            .map(|t| if t.is_dir() { "/" } else { "" })
                            .unwrap_or("");
                        let size = ent.metadata().map(|m| m.len()).unwrap_or(0);
                        names.push(format!("{name}{kind} {size}"));
                    }
                    names.sort();
                    (true, cap(&names.join("\n")))
                }
                Err(e) => (false, format!("list {path}: {e}")),
            }
        }
        "run_command" => {
            let Some(argv) = args.get("argv").and_then(|v| v.as_array()) else {
                return (false, "run_command needs argv array".into());
            };
            let argv: Vec<String> = argv
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            if argv.is_empty() || argv.len() != args["argv"].as_array().map(|a| a.len()).unwrap_or(0) {
                return (false, "run_command argv must be non-empty strings".into());
            }
            match Command::new(&argv[0]).args(&argv[1..]).current_dir(root).output() {
                Ok(out) => {
                    let text = format!(
                        "exit={}\nstdout:\n{}\nstderr:\n{}",
                        out.status
                            .code()
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "signal".into()),
                        cap(&String::from_utf8_lossy(&out.stdout)),
                        cap(&String::from_utf8_lossy(&out.stderr))
                    );
                    (out.status.success(), cap(&text))
                }
                Err(e) => (false, format!("run {}: {e}", argv[0])),
            }
        }
        other => (false, format!("unknown tool: {other}")),
    }
}
