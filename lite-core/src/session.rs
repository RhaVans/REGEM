use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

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

    pub fn messages(&self) -> Vec<Value> {
        let mut out = Vec::new();
        for r in &self.records {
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
