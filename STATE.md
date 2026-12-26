# STATE.md

Updated 2026-12-26. Route B, from zero. Source of truth is `AGENTS.md`, `ROADMAP.md`, and `PARITY.md` (F-row canonical form). Upstream spec is `antigem-src/` at `faefbcc1613c6c160b782b821f8373be16f939e0` (measured). The earlier Phase 0 survey is kept as `PARITY-PHASE0.md`.

## Current milestone

M0: Ground. In progress.

## Decisions taken 2026-12-26

- Repo. Public, named `REGEM`. Created at `https://github.com/RhaVans/REGEM` (measured from `gh repo create` output and `git remote -v`).
- App skeleton. Native Kotlin with Compose. Not Astryx. Astryx remains available for a later web surface decision only.
- PARITY form. Attached F-row file is canonical `PARITY.md`. Phase 0 file kept as `PARITY-PHASE0.md`. Attached originals were not modified.

## Last task completed

M0 step 1 and step 2, files only. CI result not yet known.

- Repo created and pushed. Commits so far are docs, then the Rust core with tests and the Android workflow, then the app skeleton.
- App skeleton added. Own `applicationId` is `io.github.rhavans.regem`. App name is `REGEM`. Icon is three prompt lines drawn as vector rectangles on a dark ground. Placeholder identity, to be judged by Reza at first install.
- `minSdk` is 24. `targetSdk` stays 28 per `AGENTS.md` ask-first rule. `extractNativeLibs` is true so the Rust `.so` loads extracted.
- Rust core gained a `cdylib` export `antigem_lite_abi` so CI can ship `libantigem_lite.so` per ABI. Host release build measured locally at 316K for the `.so` file size on disk. That is a file size, not a target build.
- CI workflow now has three jobs. `test` runs `cargo test`. `build` builds the binary for arm64-v8a and armeabi-v7a. `apk` builds the `.so` for arm64-v8a, armeabi-v7a, and x86_64, prints LOAD segment alignment, generates the Gradle wrapper, builds the debug APK, and uploads it.
- First CI run `51958205462` finished with the `test` job green and both Android binary jobs red (measured with `gh run view`). Root cause from the job log. The `cc` build script for `ring` could not find `aarch64-linux-android-clang` on PATH. Fix sets `CC`, `CXX`, and `AR` per target from the NDK clang wrappers and adds the NDK bin directory to PATH. The fix commit gets a fresh run. CI overall is not green until a full run passes.

## Protocol gap against AGENTS.md

The Rust prototype protocol does not yet match the `AGENTS.md` Protocol v1 spec. This is M1 work, recorded here so no session mistakes the prototype for spec compliance:

- Field names differ. Spec wants `type` on each message, `prompt{id,text}`, `approve{call_id,ok}`, `cancel`, and out `delta`, `tool_request`, `tool_result`, `done{id,tokens}`, `error{id,message}`. Prototype uses `method` in and `event` out with different names.
- Tools differ. Spec M1 wants read, search, edit, shell. Prototype has read_file, write_file, list_dir, run_command.
- Adapter target differs. Spec wants `https://opencode.ai/zen/v1` with `OPENCODE_API_KEY` as the first adapter. Prototype defaults to a local base URL.
- Cancel on Android must kill the process group. Prototype only sets a flag checked between chunks.
- Core PSS budget is under 10 MB over 100 turns with a 4 MB JSON-escaped context. Prototype memtest measured `pss_kb=2674` and `rss_kb=5328` with `context_json_bytes=4697285` on this 3.8 GB phone in a host build, after dropping the context. Not a phone-pass, not an Android target measurement.

## Next task

Watch the current CI run to completion. Fix skeleton or workflow failures in small commits. M0 exits only when CI is green, the debug APK artifact exists, and the baseline below is recorded.

Then in roadmap order: release signing key in GitHub secrets with a backup note for Reza. Complete PARITY from source with `check_parity.py` on the pinned commit. Phone baseline for upstream AntiGem.

## Open questions for Reza

1. Signing key custody. When the APK builds, a release keystore must be generated once. Reza chooses where the backup copy lives. The key itself never goes in chat or in the repo. Debug APKs need no key work and come first.
2. Icon judgement. The prompt-lines mark is a placeholder. Reza sees it at first install and accepts or replaces it. No other icon work is planned in M0.

## Phone tasks for Reza

Per `AGENTS.md`, the agent does not touch the phone. These are Reza-run steps.

1. Upstream baseline. With upstream AntiGem open and idle for two minutes, send one chat turn, then run a busy terminal command for two minutes. Record PSS, CPU, and heat notes for each state if a tool on the phone exposes them. Send the numbers or say which state could not be captured.
2. Skeleton install, only after CI uploads `regem-debug-apk`. Download the APK from the Actions run, install it beside AntiGem, open it, and send back whether the REGEM skeleton screen opened or the exact error text.
3. Earlier prototype artifact check (still open). Download `antigem-lite-arm64-v8a` from Actions, run `./antigem-lite memtest`, and send the five printed lines.

## Failing tests

CI run `51958205462`. The `test` job passed. Both Android binary build jobs failed in the `ring` C build because `cc-rs` could not find the Android clang tool by its default name. Workflow fix pushed after that run. No test was weakened or skipped. Dependabot dynamic runs also failed independently (measured in `gh run list`). They are not this project's test levels.

## Blockers

- M0 exit waits on a finished green CI run.
- Release signing waits on the custody answer above. It does not block the debug APK.
