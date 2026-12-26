# antigem-lite core

A small Rust binary. It runs one agent loop against an OpenAI-compatible model endpoint. It speaks Protocol v1 from the repository `AGENTS.md`. It is not the Android app yet. The Kotlin skeleton shell sits beside it at the repository root.

## Data shapes first

Three pieces, one owner each.

- Reader thread. Owns stdin. Sends raw lines to the main loop over a channel.
- Main loop. Owns stdout and protocol state. Routes `approve` and `cancel` into shared state. Prints every event from the worker.
- Turn worker thread. Owns the model stream and the tool loop for one prompt. Reads the shared cancel flag and the shared approval map.

`Session` owns the append-only file. `tools::run` owns path confinement and tool execution. `llm::stream_chat` owns the OpenAI-compatible wire format and returns text, reasoning text, accumulated tool calls, and token usage.

## Protocol v1

Transport is newline-delimited JSON on stdin and stdout. One request per line in. One event per line out. Every message carries a `type` field. Logs go to stderr, never stdout.

In, from host to core:

| Type | Fields | Effect |
|---|---|---|
| `prompt` | `id`, `text`, optional `session` | Starts one turn in a worker thread. A second prompt while one runs gets an `error` with message `busy`. Session defaults to `default`. |
| `approve` | `call_id`, `ok` | Records the decision for one `tool_request` call. |
| `cancel` | none required | Sets the cancel flag for the active turn. |

Out, from core to host:

| Type | Fields | Meaning |
|---|---|---|
| `delta` | `id`, `text` | One streamed text fragment. |
| `tool_request` | `call_id`, `tool`, `args`, `needs_approval` | Model asked for a tool. When `needs_approval` is true the worker waits for `approve` or `cancel`. |
| `tool_result` | `call_id`, `ok`, `output` | Tool finished. Output is capped at 64 KiB. |
| `done` | `id`, `tokens` | Turn finished. `tokens` sums provider usage across tool rounds. Zero when the provider sends no usage. |
| `error` | `id`, `message` | Turn failed or was cancelled. Cancel uses message `cancelled`. |

Cancel semantics. The flag is checked between streamed chunks, before each tool, during approval waits, and while a shell command runs. Shell cancel kills the process group with `SIGKILL`. A blocking socket read still delays cancel until the next chunk arrives. Phase 1 accepts that boundary.

Approval semantics. `edit` and `shell` always need approval. Denial feeds `denied by user` back to the model as the tool result and the turn continues. There is no approval timeout. Cancel ends the wait.

## Tools

All paths resolve inside `--root`, which defaults to the current directory. Escapes are rejected. Relative paths join the root. Writes need an existing parent directory.

| Tool | Approval | Behaviour |
|---|---|---|
| `read {path}` | No | UTF-8 text only. Hard cap of 256 KiB. |
| `search {query, path?}` | No | Walks the project, skips `target`, `.git`, `node_modules`, `.gradle`, and `build`. At most 2000 files and 512 KiB per file. Returns capped `path:line:text` matches. |
| `edit {path, old_text, new_text}` | Yes | Replaces exactly one occurrence. Any other occurrence count is an error and writes nothing. |
| `shell {command}` | Yes | Runs the command string with `/system/bin/sh` when present, else `sh`, with the project root as working directory. No timeout. Output and exit code are reported capped. Cancel kills the process group. |

## Sessions

One JSONL file per session under `--sessions`. Records are appended only and never rewritten. Each record carries a rising `seq`.

```json
{"seq":1,"role":"user","content":"read hello"}
{"seq":2,"role":"assistant","content":null,"reasoning_content":"kept reasoning","tool_calls":[{"id":"call_1","type":"function","function":{"name":"read","arguments":"{\"path\":\"hello.txt\"}"}}]}
{"seq":3,"role":"tool","tool_call_id":"call_1","name":"read","content":"hello lite\n"}
{"seq":4,"role":"assistant","content":"read done"}
```

Provider field `reasoning_content` is preserved on assistant records and replayed in history messages. History is rebuilt from records on every prompt, which gives resume after restart.

## Model adapter

First adapter target is `https://opencode.ai/zen/v1`. The base URL may end in `/v1`, in `/chat/completions`, or in neither. Each form resolves to the same endpoint. Key lookup order is `--api-key`, then `OPENCODE_API_KEY`, then `OPENAI_API_KEY`. Base URL lookup is `--base-url`, then `LITE_BASE_URL`, then `OPENCODE_BASE_URL`, then the Zen default. Model lookup is `--model`, then `LITE_MODEL`, then `default`. Set a real model name for the chosen provider.

`POST` carries `stream` true, function tool definitions for the four tools, and an `Authorization: Bearer` header only when a key exists. Streaming accumulates text, `reasoning_content`, split tool call arguments, and the last usage block.

## Run and test

```sh
cargo test
cargo build --release
./target/release/antigem-lite memtest
```

Tests in `tests/protocol.rs` run the real binary against a local mock model server written with the standard library only. They cover read, search, approved edit, denied edit, approved shell, shell process-group cancel, stream cancel, reasoning preservation, token totals, append-only session growth, and memtest output shape.

Memtest builds 100 turns. It JSON-escapes a context above 4 MiB on each turn and parses it back. It drops the context, then prints `turns`, `context_json_bytes`, `checksum`, `pss_kb`, and `rss_kb`. PSS comes from `/proc/self/smaps_rollup`. RSS comes from `/proc/self/status`. Either prints `unavailable` outside Linux and Android.

Budget in `AGENTS.md` is core PSS under 10 MB over those 100 turns. Last measured on the developer phone in a host release build was `pss_kb=2674` with `context_json_bytes=4697285`. That phone has 3.8 GB RAM. A 2 GB phone result is still owed and is a T4 phone test, not a CI claim.

## Android builds

`.github/workflows/android.yml` at the repository root runs tests on CI. It builds the binary for `aarch64-linux-android` and `armv7-linux-androideabi` and uploads artifacts. The `apk` job builds `libantigem_lite.so` for arm64-v8a, armeabi-v7a, and x86_64, prints LOAD segment alignment, generates the Gradle wrapper, builds the debug APK, and uploads it. Run `51959076352` went fully green with all three artifacts present (measured).
