use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

pub struct Session {
    file: File,
    records: Vec<Value>,
    seq: u64,
}

fn sanitize(id: &str) -> Option<String> {
    if id.is_empty() || id == "." || id == ".." {
        return None;
    }
    let out: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out == "." || out == ".." || out.is_empty() {
        None
    } else {
        Some(out)
    }
}

impl Session {
    pub fn open(dir: &Path, id: &str) -> Result<Session, String> {
        let safe = sanitize(id).ok_or_else(|| format!("bad session id: {id}"))?;
        std::fs::create_dir_all(dir).map_err(|e| format!("create session dir: {e}"))?;
        let path = dir.join(format!("{safe}.jsonl"));
        let mut records = Vec::new();
        if path.exists() {
            let f = File::open(&path).map_err(|e| format!("open session: {e}"))?;
            for line in BufReader::new(f).lines() {
                let line = line.map_err(|e| format!("read session: {e}"))?;
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    records.push(v);
                }
            }
        }
        let seq = records.len() as u64;
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!("open session append: {e}"))?;
        Ok(Session {
            file,
            records,
            seq,
        })
    }

    pub fn append(&mut self, mut rec: Value) -> Result<(), String> {
        self.seq += 1;
        rec["seq"] = json!(self.seq);
        let line = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
        writeln!(self.file, "{line}").map_err(|e| format!("append session: {e}"))?;
        self.file.flush().map_err(|e| format!("flush session: {e}"))?;
        self.records.push(rec);
        Ok(())
    }

    pub fn maybe_summarize(&mut self) {
        self.maybe_summarize_with(256 * 1024);
    }

    pub fn maybe_summarize_with(&mut self, limit_chars: usize) {
        let start = self
            .records
            .iter()
            .rposition(|r| r.get("role").and_then(|v| v.as_str()) == Some("summary"))
            .map(|i| i + 1)
            .unwrap_or(0);
        let slice = &self.records[start..];
        if slice.len() <= 6 {
            return;
        }
        let chars: usize = slice
            .iter()
            .map(|r| r.get("content").and_then(|v| v.as_str()).unwrap_or("").len())
            .sum();
        if chars <= limit_chars {
            return;
        }
        let first_user = slice
            .iter()
            .find(|r| r.get("role").and_then(|v| v.as_str()) == Some("user"))
            .and_then(|r| r.get("content").and_then(|v| v.as_str()))
            .unwrap_or("");
        let last_user = slice
            .iter()
            .rev()
            .find(|r| r.get("role").and_then(|v| v.as_str()) == Some("user"))
            .and_then(|r| r.get("content").and_then(|v| v.as_str()))
            .unwrap_or("");
        let mut tool_counts: Vec<String> = Vec::new();
        for r in slice {
            if r.get("role").and_then(|v| v.as_str()) == Some("tool") {
                let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("?");
                let entry = format!("{name} x");
                if let Some(slot) = tool_counts.iter_mut().find(|s| s.starts_with(&format!("{name} x"))) {
                    let n: usize = slot.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(1);
                    *slot = format!("{name} x{}", n + 1);
                } else {
                    tool_counts.push(entry);
                }
            }
        }
        let summary = format!(
            "{} earlier records omitted. First ask: {}. Tools used: {}. Last ask: {}",
            slice.len(),
            truncate(first_user, 400),
            if tool_counts.is_empty() { "none".to_string() } else { tool_counts.join(", ") },
            truncate(last_user, 200)
        );
        let _ = self.append(json!({"role":"summary","content":summary}));
    }

    pub fn messages(&self) -> Vec<Value> {
        let mut out = Vec::new();
        let start = self
            .records
            .iter()
            .rposition(|r| r.get("role").and_then(|v| v.as_str()) == Some("summary"));
        if let Some(idx) = start {
            if idx > 0 {
                let summary = self.records[idx].get("content").and_then(|v| v.as_str()).unwrap_or("");
                out.push(json!({"role":"user","content":format!("Context summary of earlier messages: {summary}")}));
            }
        }
        let from = start.map(|i| i + 1).unwrap_or(0);
        for r in &self.records[from..] {
            let role = r.get("role").and_then(|v| v.as_str()).unwrap_or("");
            match role {
                "user" => out.push(json!({"role":"user","content":r["content"]})),
                "assistant" => {
                    let mut m = json!({"role":"assistant","content":r.get("content").cloned().unwrap_or(Value::Null)});
                    if let Some(rc) = r.get("reasoning_content") {
                        if rc.as_str().map(|s| !s.is_empty()).unwrap_or(false) {
                            m["reasoning_content"] = rc.clone();
                        }
                    }
                    if let Some(tc) = r.get("tool_calls") {
                        if tc.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                            m["tool_calls"] = tc.clone();
                            if m["content"].as_str() == Some("") {
                                m["content"] = Value::Null;
                            }
                        }
                    }
                    out.push(m);
                }
                "tool" => out.push(json!({
                    "role":"tool",
                    "tool_call_id":r["tool_call_id"],
                    "content":r["content"]
                })),
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_session(tag: &str) -> (PathBuf, Session) {
        let dir = std::env::temp_dir().join(format!("regem-session-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let sess = Session::open(&dir, "unit").unwrap();
        (dir, sess)
    }

    #[test]
    fn resume_and_append_only() {
        let (dir, mut sess) = temp_session("resume");
        sess.append(json!({"role":"user","content":"first"})).unwrap();
        sess.append(json!({"role":"assistant","content":"second"})).unwrap();
        let path = dir.join("unit.jsonl");
        let before = std::fs::read_to_string(&path).unwrap();
        assert_eq!(before.lines().count(), 2);
        drop(sess);
        let reopened = Session::open(&dir, "unit").unwrap();
        let msgs = reopened.messages();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0]["content"], "first");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn summarize_omits_earlier_records() {
        let (dir, mut sess) = temp_session("summary");
        for i in 0..10 {
            sess.append(json!({"role":"user","content":format!("ask{i} {}", "x".repeat(200))})).unwrap();
            sess.append(json!({"role":"assistant","content":format!("ans{i} {}", "y".repeat(200))})).unwrap();
        }
        sess.maybe_summarize_with(1000);
        let path = dir.join("unit.jsonl");
        let lines = std::fs::read_to_string(&path).unwrap().lines().count();
        assert_eq!(lines, 21, "20 records plus 1 summary, append only");
        let msgs = sess.messages();
        assert!(msgs[0]["content"].as_str().unwrap().contains("Context summary"), "{msgs:?}");
        assert!(msgs[0]["content"].as_str().unwrap().contains("earlier records omitted"));
        let joined = serde_json::to_string(&msgs).unwrap();
        assert!(!joined.contains("ans0"), "early assistant records should be omitted after summary");
        assert!(!joined.contains("ask5"), "middle user records should be omitted after summary");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
