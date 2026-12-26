# antigem-lite core, Phase 1

A small Rust binary. It runs one agent loop. It talks to an OpenAI-compatible model endpoint. It exposes tools to that model under a strict protocol. It is not the Android app, and it has no browser or mini app surface yet. Those stay later phases per `PARITY.md` decisions.

## Data shapes first

Two shapes were considered before coding.

Shape A. One thread reads stdin, calls the model, and reads approval answers inline. Simpler, but cancel during a streamed turn has no owner and approval reading fights the stream.

Shape B. Picked. Three narrow pieces with one owner each.

- Reader thread. Owns stdin. Sends raw lines to the main loop over a channel.
- Main loop. Owns stdout and protocol state. Routes `approve` and `cancel` into shared state. Prints every event from the worker.
- Turn worker thread. Owns the model stream and the tool loop for one turn. Reads the shared cancel flag and the shared approval map.

`Session` owns the append-only file. `tools::run` owns path confinement and tool execution. `llm::stream_chat` owns the OpenAI-compatible wire format and returns text plus accumulated tool calls.

## Protocol v1

Transport is newline-delimited JSON on stdin and stdout. One request per line in. One event per line out. Diagnostics go to stderr, never stdout.

Requests from the host to the core:

| Method | Fields | Effect |
|---|---|---|
| `hello` | `protocol` | Replies `hello` with protocol version 1 and tool names. |
| `turn` | `id`, `session`, `text` | Starts one turn in a worker thread. A second turn while one runs gets a `busy` error. |
| `approve` | `id`, `approved` | Records the decision for one `approval_requested` id. |
| `cancel` | `session` | Sets the cancel flag for the active turn. |

Events from the core to the host:

| Event | Fields | Meaning |
|---|---|---|
| `hello` | `protocol`, `tools` | Handshake reply. |
| `turn_started` | `request_id`, `session` | Worker accepted the turn. |
| `token` | `request_id`, `text` | One streamed text fragment. |
| `tool_call` | `request_id`, `id`, `name`, `arguments` | Model asked for a tool. |
| `approval_requested` | `request_id`, `id`, `tool`, `arguments` | Worker waits for `approve`. Host must answer or cancel. |
| `approval_recorded` | `id`, `approved` | Main loop stored a decision. |
| `tool_result` | `request_id`, `id`, `name`, `ok`, `output` | Tool finished. Output is capped at 64 KiB. |
| `turn_done` | `request_id`, `session`, `content` | Final assistant text for the turn. |
| `turn_cancelled` | `request_id`, `session` | Cancel flag won. Partial text was saved to the session. |
| `error` | `code`, `message`, `request_id` when known | `bad_json`, `bad_method`, `busy`, `session_error`, `model_error`, `max_tool_rounds`. A turn error ends the turn. |

Cancel semantics. The flag is checked between streamed chunks, before each tool, and while waiting for approval. It does not interrupt a blocking socket read until the next chunk arrives. Phase 1 accepts that boundary. A stuck server can delay cancel by one chunk interval.

Approval semantics. `write_file` and `run_command` always need approval. Denial feeds `denied by user` back to the model as the tool result, and the turn continues. There is no approval timeout in Phase 1. Cancel ends the wait.

## Tools

All paths resolve inside `--root`. Escapes are rejected. Relative paths join the root. Writes need an existing parent directory.

| Tool | Approval | Behaviour |
|---|---|---|
| `read_file {path}` | No | UTF-8 text only. Hard cap of 256 KiB. |
| `write_file {path, content}` | Yes | Replaces the whole file. Reports bytes written. |
| `list_dir {path}` | No | Sorted `name size` lines, directories marked with a trailing slash. |
| `run_command {argv}` | Yes | Direct exec with no shell. Working directory is the root. No timeout in Phase 1. Exit code, stdout, and stderr are reported, each capped. |

## Sessions

One JSONL file per session under `--sessions`. Records are appended only. The file is never rewritten. Each record carries a rising `seq`.

```json
{"seq":1,"role":"user","content":"read hello"}
{"seq":2,"role":"assistant","content":null,"tool_calls":[{"id":"call_1","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"hello.txt\"}"}}]}
{"seq":3,"role":"tool","tool_call_id":"call_1","name":"read_file","content":"hello lite\n"}
{"seq":4,"role":"assistant","content":"read done"}
```

History for the next model call is rebuilt from these records. `user` and `assistant` carry `content`. `tool` carries `tool_call_id`, `name`, and `content`.

## Model adapter

`POST {base}/chat/completions` with `stream` true. The base URL may end in `/v1`, in `/chat/completions`, or in neither. Each form resolves to the same endpoint. `Authorization: Bearer` is sent only when a key exists. Key sources are `--api-key` first, then the `OPENAI_API_KEY` environment variable. Base URL and model come from `--base-url` and `--model`, or `LITE_BASE_URL` and `LITE_MODEL`. Tool definitions follow the OpenAI function format. Accumulation handles split tool call arguments across streamed chunks.

## Run and test

```sh
cargo test
./target/debug/antigem-lite memtest
cargo build --release
./target/release/antigem-lite memtest
```

Tests in `tests/protocol.rs` run the real binary against a local mock model server written with the standard library only. They cover a read tool turn, a write with approval, a write denied, append-only session growth, cancel during a delayed stream, and the memtest output shape.

Memtest builds 100 turns. It JSON-escapes a context above 4 MiB on each turn and parses it back. It drops the context, then prints `turns`, `context_json_bytes`, `checksum`, `pss_kb`, and `rss_kb`. PSS comes from `/proc/self/smaps_rollup`. RSS comes from `/proc/self/status`. Either prints `unavailable` outside Linux and Android.

## Android builds

`.github/workflows/android.yml` at the repository root builds `aarch64-linux-android` (arm64-v8a) and `armv7-linux-androideabi` (armeabi-v7a) on GitHub Actions and uploads one artifact per target. The workflow has not been run from this workspace because no remote exists here yet. Do not report it green until a run says so.

## Phone steps

Exact steps are in the Phase 1 handoff message. Short version is push the repository, download the artifact for your ABI, run `memtest`, run the `hello` smoke check, then report the printed PSS and RSS numbers back.
