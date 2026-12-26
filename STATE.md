# STATE.md

Updated 2026-12-26. Route B, from zero. Source of truth is `AGENTS.md`, `ROADMAP.md`, and `PARITY.md`. Upstream spec is at `faefbcc1613c6c160b782b821f8373be16f939e0`. Phase 0 survey is kept as `PARITY-PHASE0.md`.

## Current milestone

FIX-0.1 step a build is ready and waiting on Reza's phone test. FIX-0.1 overrides AGENTS.md and ROADMAP.md where they differ. OpenCode is the engine for 0.1.x. The Rust core comes later behind the same interface.

Step a shipped as GitHub Release v0.1.1 with checklist in the release notes. Measured before release. CI run `52027499002` green including new unit tests. The pinned OpenCode 2.6.7 tarball (126946683 bytes) matched its registry SHA-512 and ran `opencode v2.6.7` through the bundled glibc loader on this phone from a shell. The app setup screen itself is not phone-tested. Roadmap step a stays unchecked until Reza's install shows the version in the app.

## M0 record (superseded order, kept as evidence)

M0: Ground, code-complete. Waiting on Reza T4 phone checks to close the milestone. M1 core work below is already implemented ahead of strict roadmap order, at Reza's instruction to fix every known problem without asking further questions.

## Decisions taken 2026-12-26

- Repo is public at `https://github.com/RhaVans/REGEM` (measured).
- App skeleton is native Kotlin with Compose. Not Astryx.
- Attached F-row file is canonical `PARITY.md`. Phase 0 file kept as `PARITY-PHASE0.md`.
- Signing uses one password for both store and key, because Java PKCS12 decrypts the key with the store password. Measured in CI when a two-password keystore failed signing. Backup rules live in `SIGNING.md`. Key material lives only in GitHub secrets and in `~/.regem-signing` on Reza's phone, outside the repo.

## Last task completed

M0 code items plus four CI fix rounds, all pushed:

- CI is green end to end. Last full green run `51962281570` (measured). Jobs: `test`, `parity`, both Android binary builds, and `apk`. Artifacts: `regem-debug-apk`, `regem-release-apk`, `antigem-lite-arm64-v8a`, `antigem-lite-armeabi-v7a`. Release APK is 6.5 MB on disk from the artifact (measured) and carries a v2 signing block (measured by magic scan). Per-ABI `libantigem_lite.so` LOAD alignment is `0x4000` in CI logs (measured).
- App skeleton. Own applicationId `io.github.rhavans.regem`, app name REGEM, prompt-lines icon, `minSdk` 24, `targetSdk` 28 held by rule with the Play target lint check disabled and explained in code.
- Protocol v1 aligned to `AGENTS.md`. Messages carry `type`. In: `prompt`, `approve`, `cancel`. Out: `delta`, `tool_request`, `tool_result`, `done`, `error`. Tools are read, search, edit, shell. Edit and shell need approval. Shell cancel kills the process group. `reasoning_content` is preserved. Adapter defaults to `https://opencode.ai/zen/v1` with `OPENCODE_API_KEY` first in key lookup.
- Sessions are append-only JSONL with resume. Context summarizing is extractive and append-only. Heat hook aborts a turn at 48 C when a thermal zone value is readable.
- `check_parity.py` passes locally and in CI. Last local run printed 51 rows and 244 source tokens (measured).
- Dependencies updated. `ureq` 2.12.1 with `rustls` 0.23.49 in the lockfile. Dependabot config added for cargo and GitHub Actions.
- F01 is `ci-pass` in PARITY. T1 and T2 are green on CI. T3 does not apply to F01 because the core has no UI. T4 is still owed.

## Memory evidence

- Host release memtest on this 3.8 GB phone, measured. `context_json_bytes=4697285`, `pss_kb=2674`, `rss_kb=5328` on the last run. Earlier run `pss_kb=2780`.
- Policy target is PSS under 10 MB over 100 turns with a 4 MB JSON-escaped context. The measured shape fits the target on this phone in a host build. It is not a 2 GB phone result and not an Android target result.

## Next task

Reza T4 checks below. Then M2 workspace rows in roadmap order.

## Phone tasks for Reza (T4, the only path to phone-pass)

0. FIX-0.1 step a. Download `REGEM-0.1.1-release.apk` from the v0.1.1 release. Install and open REGEM. The setup screen shows the download size before downloading, asks first on a metered connection, then runs runtime, download, install, and version steps in order. Send the ready screen showing `opencode v2.6.7`, or the error plus Copy logs output. Optional resume check is step 7 in the release notes checklist.

1. Install test. Download `regem-release.apk` from the v0.1.0 GitHub Release. Install it beside AntiGem. Open REGEM and confirm the skeleton screen shows. Report the exact result or error text.
2. Baseline. With upstream AntiGem idle, after one chat turn, and during a busy terminal command, record PSS, CPU, and heat notes by whatever the phone exposes. Send numbers or name the state that could not be captured.
3. Core binary check, optional. Download `antigem-lite-arm64-v8a` from the release, run `./antigem-lite memtest` in Termux, and send the five printed lines.

## Agent phone test, run at Reza's instruction

Measured on this phone during the 2026-12-26 session. This does not grant phone-pass. T4 stays Reza's to grant.

- Release binary `antigem-lite-arm64-v8a` from v0.1.0 runs on the phone. It identifies as an Android 24 arm64 ELF from NDK r26d (measured with `file`). Memtest printed `turns=100`, `context_json_bytes=4697285`, `pss_kb=2815`, `rss_kb=5376` (measured).
- Protocol end to end passes on the phone against a local mock server. Read tool returned file content. Shell tool waited for approval, ran after approval, and returned its output. `done` reported 42 tokens from mock usage. Session file held 6 records with reasoning preserved (measured by driver script output).
- APK install by the agent is blocked. `pm install` returned a SecurityException for missing MANAGE_USERS permission (measured). VIEW intent and termux-open attempts did not install within polling windows. The release APK is verified structurally instead: v2 signing block present, core libraries for three ABIs inside, 16 KB alignment asserted in CI.
- Upstream AntiGem main-process PSS cannot be read from the agent sandbox. A /proc scan found no process with the app package cmdline (measured, zero matches). Baseline states need an external tool or Reza's checklist.

## Failing tests

None in the last full CI run. Older red runs and their causes stay in git history. Dependabot security runs on the old lockfile failed before the rustls update. No new Dependabot failure has been measured since the update and config commit.

## Blockers

- M0 closes only after the install test and baseline above come back from Reza.
- M2 starts after that, or earlier only on Reza's word.
