use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

pub struct StreamOut {
    pub content: String,
    pub reasoning_content: String,
    pub tool_calls: Vec<ToolCall>,
    pub tokens: u64,
}

struct Acc {
    id: String,
    name: String,
    arguments: String,
}

pub fn endpoint(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else if base.ends_with("/v1") {
        format!("{base}/chat/completions")
    } else {
        format!("{base}/v1/chat/completions")
    }
}

pub fn stream_chat(
    cfg: &Config,
    messages: &[Value],
    cancel: &AtomicBool,
    on_token: &mut dyn FnMut(&str),
) -> Result<StreamOut, String> {
    let body = json!({
        "model": cfg.model,
        "stream": true,
        "messages": messages,
        "tools": crate::tools::definitions(),
    })
    .to_string();
    let mut req = ureq::post(&endpoint(&cfg.base_url))
        .set("Content-Type", "application/json")
        .set("Accept", "text/event-stream");
    if !cfg.api_key.is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key));
    }
    let resp = req
        .send_string(&body)
        .map_err(|e| format!("model request failed: {e}"))?;
    let reader = BufReader::new(resp.into_reader());
    let mut content = String::new();
    let mut reasoning_content = String::new();
    let mut tokens: u64 = 0;
    let mut accs: BTreeMap<usize, Acc> = BTreeMap::new();
    for line in reader.lines() {
        if cancel.load(Ordering::SeqCst) {
            return Err("cancelled".into());
        }
        let line = line.map_err(|e| format!("read model stream: {e}"))?;
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data == "[DONE]" {
            break;
        }
        let Ok(v) = serde_json::from_str::<Value>(data) else {
            continue;
        };
        if let Some(usage) = v.get("usage") {
            let total = usage.get("total_tokens").and_then(|t| t.as_u64());
            let summed = match (
                usage.get("prompt_tokens").and_then(|t| t.as_u64()),
                usage.get("completion_tokens").and_then(|t| t.as_u64()),
            ) {
                (Some(p), Some(c)) => Some(p + c),
                _ => None,
            };
            if let Some(t) = total.or(summed) {
                tokens = t;
            }
        }
        let Some(delta) = v
            .get("choices")
            .and_then(|c| c.as_array())
            .and_then(|a| a.first())
            .and_then(|c| c.get("delta"))
        else {
            continue;
        };
        if let Some(text) = delta.get("reasoning_content").and_then(|c| c.as_str()) {
            reasoning_content.push_str(text);
        }
        if let Some(text) = delta.get("content").and_then(|c| c.as_str()) {
            if !text.is_empty() {
                content.push_str(text);
                on_token(text);
            }
        }
        if let Some(tcs) = delta.get("tool_calls").and_then(|t| t.as_array()) {
            for (pos, tc) in tcs.iter().enumerate() {
                let idx = tc.get("index").and_then(|i| i.as_u64()).unwrap_or(pos as u64) as usize;
                let acc = accs.entry(idx).or_insert_with(|| Acc {
                    id: String::new(),
                    name: String::new(),
                    arguments: String::new(),
                });
                if let Some(id) = tc.get("id").and_then(|i| i.as_str()) {
                    if !id.is_empty() {
                        acc.id = id.to_string();
                    }
                }
                if let Some(fnobj) = tc.get("function") {
                    if let Some(n) = fnobj.get("name").and_then(|n| n.as_str()) {
                        acc.name.push_str(n);
                    }
                    if let Some(a) = fnobj.get("arguments").and_then(|a| a.as_str()) {
                        acc.arguments.push_str(a);
                    }
                }
            }
        }
    }
    let tool_calls = accs
        .into_values()
        .map(|a| ToolCall {
            id: a.id,
            name: a.name,
            arguments: a.arguments,
        })
        .collect();
    Ok(StreamOut {
        content,
        reasoning_content,
        tool_calls,
        tokens,
    })
}
