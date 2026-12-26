# STATE.md

Updated 2026-12-26. Route B, from zero. Source of truth is `AGENTS.md`, `ROADMAP.md`, and the attached F-row `PARITY.md` (see Open questions). Upstream spec is `antigem-src/` at `faefbcc1613c6c160b782b821f8373be16f939e0` (measured).

## Current milestone

M0: Ground. In progress, blocked on decisions below.

## Last task completed

Phase 1 prototype from the earlier session (not M0 or M1 of this roadmap):

- Rust binary in `lite-core/` with NDJSON protocol, OpenAI-compatible streaming adapter, four tools (`read_file`, `write_file`, `list_dir`, `run_command`), approvals, cancel, append-only JSONL sessions, and a `memtest` subcommand.
- Measured on this phone in Termux (host release build, not an Android target artifact). `context_json_bytes=4697285`, `pss_kb=2674`, `rss_kb=5328` on the last run. An earlier run printed `pss_kb=2780`.
- Tests measured green in Termux. Full `cargo test` passed 3 of 3 before a dependency cleanup. After cleanup the main protocol test passed again. Cancel and memtest tests were not rerun after cleanup.
- `.github/workflows/android.yml` exists for `aarch64-linux-android` and `armv7-linux-androideabi`. It has never run. No remote exists.
- No APK, no app skeleton, no signing, no `check_parity.py`, and no phone baseline exist yet. All four are M0 items.

## Protocol gap against AGENTS.md

The prototype protocol does not match the `AGENTS.md` Protocol v1 spec. Gaps, to fix in M1 unless Reza rules otherwise:

- Field names differ. Spec wants `type` on each message, `prompt{id,text}`, `approve{call_id,ok}`, `cancel`, and out `delta`, `tool_request`, `tool_result`, `done{id,tokens}`, `error{id,message}`. Prototype uses `method` in and `event` out with different names.
- Tools differ. Spec M1 wants read, search, edit, shell. Prototype has read_file, write_file, list_dir, run_command.
- Adapter target differs. Spec wants `https://opencode.ai/zen/v1` with `OPENCODE_API_KEY` as the first adapter. Prototype defaults to a local base URL.
- Cancel on Android must kill the process group. Prototype only sets a flag checked between chunks.
- Core PSS budget is under 10 MB over 100 turns with a 4 MB JSON-escaped context. Prototype memtest measured PSS under that figure, but after dropping the context, on a 3.8 GB phone, in a host build. It is not a phone-pass and not an Android target measurement.

## Next task

M0 first unchecked item. Create the repo. Blocked on the visibility and name decision below.

Then in roadmap order: CI for core plus an empty app skeleton on arm64, armv7, and x86_64. Own name, icon, and applicationId. Release signing key in GitHub secrets with a backup note for Reza. Complete PARITY from source with `check_parity.py` on the pinned commit. Phone baseline for upstream AntiGem PSS, CPU, and heat.

## Open questions for Reza

1. Repo visibility and name. Roadmap M0 says ask. Public gets free standard runners. `gh` is logged in as `RhaVans` (measured). No repository has been created in this session.
2. App skeleton stack. M0 exit needs an installable APK. Options are native Kotlin with Compose, an Astryx web shell, or core-only CI first with the skeleton deferred. Astryx was loaded this session at Reza's request. It produces web UI, not an APK.
3. Canonical PARITY file. Workspace `PARITY.md` is the earlier Phase 0 file with 302 rows and no F-IDs. The attached file is the F01 to F74 map that `ROADMAP.md` and `AGENTS.md` point at. One of them must become canonical, or they must merge. Attached originals were not modified or copied over the workspace file.

## Phone tasks for Reza

Per `AGENTS.md`, the agent does not touch the phone. These are Reza-run steps.

1. Upstream baseline. With upstream AntiGem open and idle for two minutes, send one chat turn, then run a busy terminal command for two minutes. Record PSS, CPU, and heat notes for each state if a tool on the phone exposes them. Send the numbers or say which state could not be captured.
2. Prototype artifact (earlier session, still open). Push this workspace to the new repo, download the `antigem-lite-arm64-v8a` artifact from Actions, run `./antigem-lite memtest`, and send back the five printed lines.

## Failing tests

None known. Last measured state is in Last task completed. CI state is unknown because CI has never run.

## Blockers

- Repo creation waits on question 1.
- App skeleton waits on question 2.
- PARITY canonical form waits on question 3.
- Signing key work waits on the repo existing. A generated key must never be printed in chat. Backup instructions for Reza come before any signing use.
