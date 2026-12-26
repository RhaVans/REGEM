use serde_json::{json, Value};
use std::io::Read;

const TARGET: usize = 4 * 1024 * 1024;
const TURNS: usize = 100;

fn proc_kb(path: &str, key: &str) -> Option<u64> {
    let mut s = String::new();
    std::fs::File::open(path).ok()?.read_to_string(&mut s).ok()?;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            return rest.trim().strip_suffix("kB").and_then(|n| n.trim().parse().ok());
        }
    }
    None
}

pub fn run() -> i32 {
    let pattern = "abcd\"<tag>&\\path ";
    let pad: String = pattern.repeat(TARGET / (TURNS * 2) / pattern.len() + 1);
    let mut context_bytes: usize = 0;
    let mut checksum: u64 = 0;
    {
        let mut records: Vec<Value> = Vec::new();
        for turn in 1..=TURNS {
            records.push(json!({"role":"user","content":format!("turn {turn} {pad}")}));
            records.push(json!({"role":"assistant","content":format!("answer {turn} {pad}")}));
            let serialized = serde_json::to_string(&records).expect("serialize context");
            context_bytes = serialized.len();
            let parsed: Value = serde_json::from_str(&serialized).expect("parse context");
            checksum = checksum.wrapping_add(parsed.to_string().len() as u64);
        }
    }
    let pss = proc_kb("/proc/self/smaps_rollup", "Pss:");
    let rss = proc_kb("/proc/self/status", "VmRSS:");
    println!("turns={TURNS}");
    println!("context_json_bytes={context_bytes}");
    println!("checksum={checksum}");
    match pss {
        Some(v) => println!("pss_kb={v}"),
        None => println!("pss_kb=unavailable"),
    }
    match rss {
        Some(v) => println!("rss_kb={v}"),
        None => println!("rss_kb=unavailable"),
    }
    0
}
