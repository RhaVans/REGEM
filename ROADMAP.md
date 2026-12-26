# ROADMAP.md: to v1.0.0

## Route: B, from zero (chosen by Reza)
New code for every PARITY row. Upstream AntiGem is the specification.
Every milestone ends in an installable release on GitHub Releases (M1 = 0.1.0,
M2 = 0.2.0, and so on to M9 = 0.9.0), so Reza can use the work as it grows.

## 0.1.0 working app (FIX-0.1, before M1)

- [ ] a. Setup installs the runtime and `opencode --version` shows in the app.
- [ ] b. Server plus WebView. One real coding task works end to end.
- [ ] c. Userland, terminal, git, preview.
- [ ] d. Background service, errors, logs. Release 0.1.0.

## Test levels
- T1: unit tests on CI.
- T2: integration tests against a mock model server on CI.
- T3: instrumented UI tests on an Android emulator on CI (add an x86_64 build).
- T4: phone checklist run by Reza. Only T4 gives `phone-pass`.

`ci-pass` = every test level that applies, T1 to T3, is green.

## M0: Ground
- [ ] Create the repo (a public one gets free standard CI runners; ask Reza).
- [ ] CI: build the Rust core and an empty app skeleton (arm64, armv7, x86_64);
      run tests; upload artifacts.
- [ ] Own name, icon and applicationId, so it installs beside AntiGem.
- [ ] Release signing key in GitHub secrets; tell Reza how to keep a backup.
- [ ] Complete PARITY.md from source. CI runs `check_parity.py` on the pinned commit.
- [ ] Baseline on Reza's phone: upstream AntiGem PSS, CPU and heat (idle, chatting,
      terminal busy). Without it, "lighter" cannot be shown.
Exit: CI green, installable APK, baseline recorded.

## M1: Core (F01)
- [ ] Protocol v1, OpenCode Zen adapter, read/search/edit/shell, approvals, cancel.
- [ ] Append-only sessions, resume, context summarizing.
- [ ] Heat governor hook. 100-turn memory test with a 4 MB context.
Exit: in Termux on the phone, it fixes a failing test in a small sample project.

## M2: Workspace (F02 to F09)
Terminal, Linux environment, files, IDE, Git hosts, run/preview, checkpoints, storage.
Build the headless half now, used from Termux. Their screens are finished in M3, and a
row reaches phone-pass only when both halves work.
Exit: clone, edit, run, commit and push from the phone; restore a checkpoint.

## M3: App shell (F10 to F18)
Chat UI on the core, onboarding, settings, notifications, background service, look, audio.
Exit: a new install reaches a working coding chat with no Termux commands typed.

## M4: Agents (F20 to F28)
Claude Code, Codex, OpenCode, Antigravity, DeepSeek Harness, local models, memory, MCP.
Check each vendor's terms first. Each agent is optional and unmodified.
Exit: each enabled agent edits a file; idle ones are stopped and memory returns.

## M5: Browser and device (F30 to F35)
## M6: Remote (F40 to F42)
F42 needs a PC to verify. Build it on CI; Reza may waive phone-pass.
## M7: Assistant and teams (F50 to F54)
## M8: Advanced tools (F60 to F64)
## M9: Extras (F70 to F74)

For M5 to M9, the exit is: every row has written acceptance steps (taken from upstream
behavior before coding), passes T1 to T3 and then T4, and frees its memory on close.

## M10: Release 1.0.0
- [ ] Every PARITY row is phone-pass, or waived by Reza by name.
- [ ] Memory budgets met; compare with the M0 baseline and publish both.
- [ ] Fresh install, upgrade install, offline start, denied permissions, low storage,
      killed process and reboot all behave.
- [ ] Security pass: keys, approvals, exported components, local ports, update signing.
- [ ] 7 days of Reza's normal use with no data loss and no unresolved crash.
- [ ] GPL-3.0 license, attribution, source link, changelog, signed APK on GitHub Releases.

## After 1.0.0
Shrink the biggest measured cost first. One change, one measurement.
