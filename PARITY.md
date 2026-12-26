# PARITY.md: AntiGem feature map

Pinned upstream: antigem/antigem@faefbcc1613c6c160b782b821f8373be16f939e0 (2026-12-26).

Completed in M0 from source. Phase 0 source tracing lives in `PARITY-PHASE0.md` and backs the source paths, headless commands, and budgets below. `python3 check_parity.py --root antigem-src` verifies every source token in this file against the pinned tree. CI runs the same check in the `parity` job.

Headless values follow the roadmap. Status values are `todo`, `built`, `ci-pass`, `phone-pass`, and `waived`. Only Reza can set `phone-pass` (T4) or `waived`. Nothing below is `phone-pass`.

Memory budget column states a target, with metric PSS unless a row says disk. Targets marked `*` are provisional guesses until measured on the target phone, per the budget policy in `AGENTS.md`. The one policy number with a measured shape behind it is F01. Its memtest measured `pss_kb=2674` with `context_json_bytes=4697285` in a host release build on a 3.8 GB phone, after dropping the context. That is not a T4 result.

## M1: Core

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F01 | Built-in Rust agent: loop, tools, approvals, sessions | yes | Binary speaks Protocol v1 on stdin and stdout. Model adapter posts to https://opencode.ai/zen/v1 by default | PSS under 10 MB over 100 turns with a 4 MB JSON-escaped context | ci-pass | `agy_ide_bridge/main.go` `agy_ide_bridge/pkg/headless` `agy_ide_bridge/pkg/procgroup` |

## M2: Workspace

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F02 | Terminal: sessions, keys, gestures, Termux support and API | part | Bridge `GET /api/term/ws`, `GET /api/term/list`, `POST /api/term/kill`. Phone terminal screens have no CLI | PSS ≤200 MB* core-open, PTY children extra | todo | `agy_ide_bridge/pkg/term` `termux-terminal-emulator-build` `S:TERMINAL` `S:TERMUX_API` `TerminalActivity.kt` |
| F03 | Linux environment: Ubuntu, chroot, packages, backup | yes | Shell tools inside the environment. Package and chroot operations are environment commands, not app commands | Disk by rootfs and packages. RAM follows child processes | todo | `data/local` `data/local/chroot` `S:UBUNTU_CHROOT` `scripts/backup_projects.sh` |
| F04 | Files, file picker, documents provider | part | Bridge `/api/fs/*` routes for browse, stat, transfer, delete, compress, extract, search, raw, upload | bridge ≤64 MB* plus app page | todo | `ui/files` `data/files/FileExplorerApi.kt` `data/files/AntiGemDocumentsProvider.kt` `S:FILE_PICKER` `C:DocumentsProvider` `C:FileProvider` |
| F05 | IDE, editor, project scan | part | Bridge `/api/tree`, `/api/file/*`, `/api/projects*`, `/api/search*`. Editor view itself has no headless form | PSS ≤200 MB* core-open with Sora view live | todo | `ui/ide/IdeScreen.kt` `ui/ide/CodeEditorView.kt` `data/daemon/IdeApiClient.kt` `agy_ide_bridge/pkg/handlers` `agy_ide_bridge/pkg/scanner` |
| F06 | Git, GitHub, GitLab | yes | Bridge `/api/git/*` over system git. GitHub via `gh` CLI and GitLab via `glab` CLI in the environment | bridge ≤64 MB*, git child output capped | todo | `agy_ide_bridge/pkg/git` `data/github/GitHubManager.kt` `data/gitlab/GitLabManager.kt` `S:GITHUB` `S:GITLAB` |
| F07 | Run, commands, preview, run logs | yes | `.antigem/run.json` config plus plain shell build commands. Local runs use a PTY, remote runs use tmux over SSH | PSS ≤200 MB* core-open, run children extra | todo | `data/run/RunManager.kt` `data/ide/RunConfigManager.kt` `ui/run` `agy_ide_bridge/pkg/runlog` `S:COMMANDS` |
| F08 | Checkpoints, backups, data protection | yes | Bridge `/api/checkpoints/*`. Backup scripts in the environment | Disk cap 500 MB per project by default in upstream settings (source claim) | todo | `data/checkpoint` `agy_ide_bridge/pkg/checkpoint` `ui/checkpoint` `S:PROJECT_CHECKPOINTS` `S:BACKUPS` `S:DATA_PROTECTION` |
| F09 | Storage analyzer, cleanup, app reset | yes | Scan is UI driven in upstream. Recycle expiry runs as a daily worker | Scan heap bounded in source. Peak unmeasured, target ≤50 MB* incremental | todo | `ui/files/StorageAnalyzer.kt` `data/files/storage` `S:APP_RESET` `C:ManageSpace` |

## M3: App shell

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F10 | App shell, navigation, drawer, pills, chat screen | no | Pane names are string-addressable. No pane runs headless in the app process | PSS ≤100 MB* idle, ≤200 MB* one pane open | todo | `ui/navigation` `ui/drawer` `ui/chat/ChatScreen.kt` `AppViewMode.kt` `S:MAIN` `S:BOTTOM_NAVIGATION` `S:PILL_PAGES` `S:FLOATING_PILLS` `C:MainActivity` |
| F11 | Chat engine: streaming, history, queue, pins, links | yes | Library level in `chat-engine` and `chat-models`, reused by desktop tests. App chat needs the bridge for remote agents | Library cost inside core-open budget | todo | `chat-engine/src/main/java/ai/antigem/domain/chat` `chat-models/src/main/java/ai/antigem/domain/model` `data/agent/AgentChatBackend.kt` `wire-proto/src` `agy_ide_bridge/pkg/transcript` `S:MESSAGE_QUEUE` |
| F12 | Onboarding | no | None | Installer screen only during first setup | todo | `ui/onboarding` `MainActivity.kt` |
| F13 | Settings, preferences, config | part | Jarvis-tagged rows through MCP settings tools where tagged. Most pages are UI only | ≤20 MB* incremental per page open | todo | `ui/settings` `data/preferences` `agy_ide_bridge/pkg/config` `ui/settings/SettingsSection.kt` |
| F14 | Notifications and attention | part | Notification actions for approve, deny, and question answers land on a receiver | n/a | todo | `data/attention` `ui/attention` `agy_ide_bridge/pkg/attention` `S:NOTIFICATIONS` `C:AttentionActionReceiver` |
| F15 | Background services, battery, recovery, connections | yes | WorkManager periodic workers and boot recovery receiver intents | Per service ≤40 MB* while running | todo | `data/service` `data/daemon` `data/power` `data/receiver` `S:BATTERY` `S:CONNECTIONS` `C:BackgroundRecoveryReceiver` `C:TermuxService` |
| F16 | Themes, fonts, text size, wallpapers, appearance | no | Theme MCP tools `theme_list`, `theme_get`, `theme_tokens`, `theme_apply`, `theme_set_mode` reach core state without a screen | Blur cost unmeasured. Lite theme must fit core-open budget | todo | `theme` `ui/settings/appearance/ThemesPage.kt` `S:THEMES` `S:CUSTOM_FONTS` `S:TEXT_SIZE` `S:GLASS_MOTION` `S:CHAT_WALLPAPER` |
| F17 | Read aloud, audio, media, STEM rendering | part | Media session intents. STEM bundle split between assets and downloads was not determined in Phase 0 | Unknown. ≤40 MB* service while playing | todo | `data/audio` `data/media` `data/render` `S:READ_ALOUD` `S:STEM_RENDERING` `C:MediaPlaybackService` |
| F18 | Plumbing: security, network, crash handling | yes | Crash screen runs in its own `:crash` process. Security and network helpers are library code | Crash process only after a crash | todo | `crash` `data/security` `data/http` `data/web` `data/clipboard` `data/context` `agy_ide_bridge/pkg/security` `agy_ide_bridge/pkg/androidcerts` `agy_ide_bridge/pkg/androiddns` `agy_ide_bridge/pkg/buildinfo` `C:CrashActivity` `C:InitializationProvider` |

## M4: Agents

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F20 | Agent picker, models, agent history | part | Bridge `/api/models`, `/api/models/refresh`, `/api/quotas`. Picker itself is a screen | Catalog download disk unmeasured | todo | `ui/agents` `ui/models` `agy_ide_bridge/pkg/models` `S:AGENT_SELECTION` `S:AGENTS` |
| F21 | Claude Code | yes | Bridge `--headless-agents=claude` on Linux headless. Per-chat process with stream-json output | One process per chat. RAM unmeasured | todo | `ui/claude` `agy_ide_bridge/pkg/claude` `data/agent/claude` `S:CLAUDE` |
| F22 | Codex | yes | Bridge `--headless-agents=codex`. One stdio app-server process | RAM unmeasured | todo | `ui/codex` `agy_ide_bridge/pkg/codex` `data/agent/codex` `S:CODEX` |
| F23 | OpenCode | yes | Bridge `--headless-agents=opencode`. One `opencode serve` process | Disk near 250 MB for the binary (source claim). RAM unmeasured | todo | `ui/opencode` `agy_ide_bridge/pkg/opencode` `data/agent/opencode` `S:OPENCODE` |
| F24 | Antigravity: accounts, hub, rules, cloud, voice call | part | Hub HTTP RPC and `--headless-agents=agy`. Install jobs under `/api/agy/cli/` | Hub RAM unmeasured | todo | `agy_ide_bridge/pkg/hub` `ui/cloud` `data/agent/agy` `S:ANTIGRAVITY` `S:AGY_CLOUD` `C:AgyVoiceCallService` |
| F25 | DeepSeek Harness | yes | Bridge `--headless-agents=dsh`. One `dsh --profile sdk` process | Disk near 1.5 GB install space (source claim). RAM unknown | todo | `ui/dsh` `agy_ide_bridge/pkg/dsh` `data/agent/dsh` `S:DSH` |
| F26 | Local models | yes | Bridge `/api/localllm/` routes. Inference needs the app process | Catalog models 1.6 to 4.9 GB with MinRAM 6 to 12 GB (source claim). Exceeds low-end target | todo | `ui/local` `data/localllm` `agy_ide_bridge/pkg/localllm` `S:LOCAL` |
| F27 | Agent memory and global context | yes | Files on the agent host read through agent tools | Prompt token cost, not RAM. Unmeasured | todo | `data/memory` `agy_ide_bridge/pkg/memory` `S:GLOBAL_CONTEXT` `S:MEMORY_LIST` `S:AGENT_MEMORY` |
| F28 | MCP, skills, plugins, slash commands | yes | MCP over HTTP per agent. Bridge `/api/mcp/config`, `/api/agent-skills/`, `/api/custom-plugins/` | Per-server cost is external. Budget by allowlist decision | todo | `data/skills` `agy_ide_bridge/pkg/plugins` `agy_ide_bridge/pkg/commands` `S:MCP` `S:SKILLS_PLUGINS` `S:PLUGIN_REPOSITORIES` `S:SLASH_COMMANDS` `S:EXTENSIONS` |

## M5: Browser and device

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F30 | Browser and web extensions | no | MCP at `/browser` in the in-app bridge server. Extensions run in a Node host process | WebView per tab unmeasured. Node host is a second runtime | todo | `ui/browser` `extensions/google-flow` `S:WEBVIEW_EXTENSIONS` |
| F31 | Mini apps | no | `mini_app_developer_mcp` HTTP for build and sign flows. Install needs user confirmation | WebView per app origin. Cost unmeasured and expected high | todo | `ui/miniapps` `data/miniapps` `C:MiniAppLaunchActivity` |
| F32 | Android automation: accessibility, admin, Shizuku, routines | part | `android_automation_mcp` through the in-app bridge server. Shell extras through ADB, Shizuku, or root paths | Per service ≤40 MB* | todo | `data/automation` `data/admin` `data/adb/DeviceAccess.kt` `S:DEVICE_TOOLS` `S:ANDROID_AUTOMATION` `C:AutomationAccessibilityService` `C:AntiGemDeviceAdminReceiver` `C:ShizukuProvider` `C:RoutineAlarmReceiver` |
| F33 | ADB and wireless debugging | yes | `POST /api/device/exec` in the in-app bridge server. Plain `adb` in a terminal also works | Per service ≤40 MB* | todo | `data/adb` `S:ADB_CONNECT` `C:AdbPairingService` |
| F34 | Android development tools | part | Shell build commands in the environment. SDK kits download at setup | Toolkit disk is large. Not measured | todo | `data/androiddev` `ui/settings/AndroidDevScreen.kt` `S:ANDROID_DEV` |
| F35 | Developer options, diagnostics, troubleshooting | part | None found | Overlays off by default. Cost unknown while on | todo | `data/debug` `S:DIAGNOSTICS` `S:DEVELOPER` `S:DEV_LOGS` `S:TROUBLESHOOT` `S:UTILITIES` |

## M6: Remote

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F40 | Remote servers, SSH, local bridge | yes | Server-side bridge flags on the host. Phone holds one persistent SSH control session | Remote cost is off-phone. One phone session | todo | `data/remote` `data/ssh` `ui/settings/connections/ServerPage.kt` `S:SERVERS` `S:SERVER_ADDRESSES` |
| F41 | Connect to PC and device link | part | Bridge `--link-only`, `--link-ipc`, `--link-managed`, `--link-console`, `--link-admin` on the host side | Phone side is one session. VPS example uses MemoryMax 1G in the server doc (source example) | todo | `data/pc` `data/devicelink` `agy_ide_bridge/pkg/devicelink` `S:CONNECT_PC` `docs/connect-to-pc-protocol.md` |
| F42 | Desktop app (needs a PC to verify) | no | Only `--language=` and `--link=` arguments found in the desktop entry point | Out of Android scope | todo | `desktop/desktopApp/src/main/kotlin/ai/antigem/desktop/Main.kt` |

## M7: Assistant and teams

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F50 | Jarvis assistant and app guide | part | `jarvis_mcp` HTTP tools in the in-app bridge server, including settings get and set | Always-attached cost unmeasured. Mic service ≤40 MB* per service budget | todo | `data/jarvis` `ui/jarvis` `S:JARVIS` `C:JarvisService` `app-guide/README.md` |
| F51 | Voice and voice calls | part | None found. Audio streams to hub or Codex voice paths | Mic service ≤40 MB* per service budget | todo | `data/voice` `ui/voice` `C:AgyVoiceCallService` `C:VoiceCallTileService` |
| F52 | Teams | part | `team_mcp` HTTP at `/team`. Routines do not start the app when closed | Member turns multiply agent process cost | todo | `data/teams` `ui/teams` `S:TEAMS` |
| F53 | Floating chat bubble | no | `antigem://float` home link. Legacy bubble composable had no callers found in Phase 0 | Overlay surface cost unmeasured | todo | `ui/bubble/FloatingChatActivity.kt` `ui/bubble/FloatingBubbleView.kt` `C:FloatingChatActivity` |
| F54 | Home screen, widgets, script shortcuts | part | Signed `antigem://` links from widgets and shortcuts. Script shortcuts run `~/.shortcuts` entries | n/a until tapped. Widget refresh cost unmeasured | todo | `data/homescreen` `ui/homescreen` `S:HOME_SCREEN` `C:ChatsWidgetReceiver` `C:ScriptControlsService` `C:HomeLaunchActivity` |

## M8: Advanced tools

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F60 | Network Interceptor | part | `netcap serve`, `netcap tools`, `netcap <tool>`, `netcap hook -- cmd` | Engine RAM unmeasured. Disk near 7.5 MB download (source claim) | todo | `data/netcap` `ui/netcap` `netcap/cmd/netcap/main.go` `netcap/cli/cli.go` `S:NETWORK_INTERCEPTOR` `C:NetcapVpnService` `C:InterceptorActivity` |
| F61 | Virtual screen | part | No CLI found. Binder IPC plus app calls | Helper process cost unmeasured. API 30 minimum in source | todo | `data/vscreen` `ui/vscreen` `C:VScreenActivity` `C:VScreenBinderProvider` |
| F62 | X11 display | no | `termux-x11` command comes from the downloaded companion package, not this tree | Companion APK plus desktop packages. Disk unmeasured | todo | `data/x11/X11DesktopManager.kt` `S:X11_DESKTOP` |
| F63 | Rea (describe from source) | part | None in app. Setup files download on demand per the settings screen source claim | Download disk unmeasured | todo | `data/rea` `S:REA` `S:REA_GROUPS` |
| F64 | EGM (describe from source) | part | EGM downloads skills from GitHub in its setup flow (source claim in settings text) | Prompt and download disk unmeasured | todo | `data/egm` `S:EGM` `S:EGM_SETUP` |

## M9: Extras

| ID | Feature | Headless | Headless command | Memory budget (target) | Status | Source |
|---|---|---|---|---|---|---|
| F70 | Languages and translation | part | Language MCP exists by glob in Phase 0. Packs download from the language repository | ≤8 MB per pack (source claim) | todo | `i18n-core/src/main/java/ai/antigem/i18n/I18n.kt` `data` `i18n/LanguageRepo.kt` `S:LANGUAGE` |
| F71 | Pets | no | `pet_mcp` HTTP tools in the in-app bridge server | Frame loop pauses when still (source claim). Low-end cost unmeasured | todo | `pet-engine/src/main/java/ai/antigem/ui/components/pet/PetSim.kt` `ui/components/pet` `S:PETS` `S:MY_PETS` |
| F72 | Notes | part | `notes_mcp` HTTP in the in-app bridge server | Small JSON store. n/a | todo | `data/notes` `ui/notes` |
| F73 | Private space | part | None by design. No MCP, no bridge endpoint, no search hook (source claim) | Argon2id working set 64 MiB during unlock (source claim) | todo | `data/privatespace` `ui/privatespace` |
| F74 | Updater, changelog, about, donate | part | WorkManager periodic update check, default 12 h (source claim) | One APK download at a time (inferred) | todo | `data/updater` `data/changelog` `ui/updater` `ui/donate` `S:UPDATES` `S:CHANGELOG` `S:ABOUT` `S:DONATE` |

## Cannot be headless, or cannot be shrunk

Full reasons with source evidence live in `PARITY-PHASE0.md`. Summary for the lite route:

- Browser pane, X11, virtual screen, and mini apps need WebView, a downloaded companion app, a privileged helper process, or per-app WebViews. Each stays UI bound in upstream.
- Android automation, ADB pairing, Shizuku, root access, VPN capture consent, home widgets, tiles, and overlay surfaces are Android framework surfaces by construction.
- Private Space is headless-free by design. Unlocked keys live only in process memory.
- Local models exceed a low-end target by catalog design. Catalog minimums in source are 1.6 GB models and 6 GB MinRAM.
- The phone terminal environment downloads at first setup. Its emulator submodule is empty in a shallow clone, so that part is unverifiable until submodules init.
- OpenCode and DeepSeek Harness installs carry large disk costs in source claims. Running either agent off-phone removes that cost from the phone.
- The existing `--headless` bridge mode is Linux only. It does not run as a headless server inside phone Termux.

## Settings index

Every `SettingsSection` entry from the pinned enum is traced per page in `PARITY-PHASE0.md`. The enum holds 190 entries at the pinned commit. This F-row file groups them under F13 and the feature rows above. Per-row Jarvis tags were not enumerated in Phase 0 and remain an M3-era task.
