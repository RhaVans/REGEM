# PARITY.md: AntiGem feature map

Pinned upstream: antigem/antigem@faefbcc (2026-12-26).
Built from folder, settings and manifest names, not a line-by-line read. In M0, open each row's source, add missing sub-features, and set headless command and memory budget.

Headless: yes, part or no (a first guess). Status: todo, built, ci-pass, phone-pass, waived (only Reza can waive).

## M1: Core

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F01 | Built-in Rust agent: loop, tools, approvals, sessions | yes | todo | `pkg/headless pkg/procgroup pkg/cliutil` |

## M2: Workspace

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F02 | Terminal: sessions, keys, gestures, Termux support and API | part | todo | `pkg/term mod/termux-terminal-emulator mod/termux-am S:TERMINAL S:TERMUX C:^Termux C:TerminalActivity C:TermAlias` |
| F03 | Linux environment: Ubuntu, chroot, packages, backup | yes | todo | `pkg/relocate pkg/phoneenv pkg/nativehost S:UBUNTU S:ENVIRONMENT` |
| F04 | Files, file picker, documents provider | part | todo | `ui/files data/files data/file S:FILE_PICKER C:DocumentsProvider C:FileProvider` |
| F05 | IDE, editor, project scan | part | todo | `ui/ide data/ide pkg/scanner` |
| F06 | Git, GitHub, GitLab | yes | todo | `pkg/git data/github data/gitlab S:GITHUB S:GITLAB` |
| F07 | Run, commands, preview, run logs | yes | todo | `ui/run data/run pkg/preview pkg/runlog S:COMMANDS` |
| F08 | Checkpoints, backups, data protection | yes | todo | `ui/checkpoint data/checkpoint pkg/checkpoint S:PROJECT_CHECKPOINTS S:BACKUPS S:DATA` |
| F09 | Storage analyzer, cleanup, app reset | yes | todo | `pkg/storage S:APP_RESET C:ManageSpace` |

## M3: App shell

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F10 | App shell, navigation, drawer, pills, chat screen | no | todo | `ui/main ui/navigation ui/drawer ui/components ui/foundation ui/chat S:MAIN S:BOTTOM_NAVIGATION S:PILL S:FLOATING_PILLS C:^MainActivity$` |
| F11 | Chat engine: streaming, history, queue, pins, links | yes | todo | `data/agent mod/chat-engine mod/chat-models mod/wire-proto pkg/transcript pkg/ws pkg/handlers S:CHAT S:MESSAGE` |
| F12 | Onboarding | no | todo | `ui/onboarding` |
| F13 | Settings, preferences, config | part | todo | `ui/settings data/preferences pkg/config` |
| F14 | Notifications and attention | part | todo | `ui/attention data/attention pkg/attention S:NOTIFICATIONS C:Attention` |
| F15 | Background services, battery, recovery, connections | yes | todo | `data/service data/daemon data/power data/receiver S:BATTERY S:CONNECTIONS C:BackgroundRecovery` |
| F16 | Themes, fonts, text size, wallpapers, appearance | no | todo | `theme S:THEMES S:CUSTOM_FONTS S:TEXT_SIZE S:APPEARANCE S:GLASS_MOTION` |
| F17 | Read aloud, audio, media, STEM rendering | part | todo | `data/audio data/media data/render S:READ_ALOUD S:STEM C:MediaPlayback` |
| F18 | Plumbing: security, network, crash handling | yes | todo | `app domain crash data/http data/web data/clipboard data/security data/context pkg/security pkg/androidcerts pkg/androiddns pkg/buildinfo mod/app C:CrashActivity C:InitializationProvider` |

## M4: Agents

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F20 | Agent picker, models, agent history | part | todo | `ui/agents ui/models pkg/models S:AGENT S:AGENTS` |
| F21 | Claude Code | yes | todo | `ui/claude pkg/claude S:CLAUDE` |
| F22 | Codex | yes | todo | `ui/codex pkg/codex S:CODEX` |
| F23 | OpenCode | yes | todo | `ui/opencode pkg/opencode S:OPENCODE` |
| F24 | Antigravity: accounts, hub, rules, cloud, voice call | part | todo | `pkg/hub ui/cloud S:AGY S:ANTIGRAVITY C:AgyVoiceCall` |
| F25 | DeepSeek Harness | yes | todo | `ui/dsh pkg/dsh S:DSH` |
| F26 | Local models | yes | todo | `ui/local data/local data/localllm pkg/localllm S:LOCAL` |
| F27 | Agent memory and global context | yes | todo | `data/memory pkg/memory S:GLOBAL_CONTEXT S:MEMORY_LIST` |
| F28 | MCP, skills, plugins, slash commands | yes | todo | `data/skills pkg/plugins pkg/commands S:MCP S:SKILLS_PLUGINS S:PLUGIN S:SLASH_COMMANDS S:EXTENSIONS` |

## M5: Browser and device

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F30 | Browser and web extensions | no | todo | `ui/browser mod/extensions S:WEBVIEW_EXTENSIONS` |
| F31 | Mini apps | no | todo | `ui/miniapps data/miniapps C:MiniApp` |
| F32 | Android automation: accessibility, admin, Shizuku, routines | part | todo | `data/automation data/admin S:DEVICE_TOOLS S:ANDROID_AUTOMATION C:Automation C:DeviceAdmin C:Shizuku C:RoutineAlarm` |
| F33 | ADB and wireless debugging | yes | todo | `data/adb S:ADB_CONNECT C:AdbPairing` |
| F34 | Android development tools | part | todo | `data/androiddev S:ANDROID_DEV` |
| F35 | Developer options, diagnostics, troubleshooting | part | todo | `data/debug S:DIAGNOSTICS S:DEVELOPER S:DEV S:TROUBLESHOOT S:UTILITIES` |

## M6: Remote

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F40 | Remote servers, SSH, local bridge | yes | todo | `data/remote data/ssh S:SERVER S:SERVERS` |
| F41 | Connect to PC and device link | part | todo | `ui/pc data/pc data/devicelink pkg/devicelink S:CONNECT_PC` |
| F42 | Desktop app (needs a PC to verify) | no | todo | `mod/desktop` |

## M7: Assistant and teams

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F50 | Jarvis assistant and app guide | part | todo | `ui/jarvis data/jarvis S:JARVIS C:Jarvis mod/app-guide` |
| F51 | Voice and voice calls | part | todo | `ui/voice data/voice C:VoiceCall` |
| F52 | Teams | part | todo | `ui/teams data/teams S:TEAMS` |
| F53 | Floating chat bubble | no | todo | `ui/bubble C:FloatingChat` |
| F54 | Home screen, widgets, script shortcuts | part | todo | `ui/homescreen data/homescreen S:HOME C:Widget C:Script C:HomeLaunch` |

## M8: Advanced tools

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F60 | Network Interceptor | part | todo | `ui/netcap data/netcap netcap/ S:NETWORK_INTERCEPTOR C:Netcap C:Interceptor` |
| F61 | Virtual screen | part | todo | `ui/vscreen data/vscreen C:VScreen` |
| F62 | X11 display | no | todo | `data/x11 S:X11` |
| F63 | Rea (describe from source) | part | todo | `data/rea S:REA` |
| F64 | EGM (describe from source) | part | todo | `data/egm S:EGM` |

## M9: Extras

| ID | Feature | Headless | Status | Source |
|---|---|---|---|---|
| F70 | Languages and translation | part | todo | `mod/i18n-core i18n S:LANGUAGE` |
| F71 | Pets | no | todo | `mod/pet-engine S:PET S:PETS S:MY_PETS` |
| F72 | Notes | part | todo | `ui/notes data/notes` |
| F73 | Private space | part | todo | `ui/privatespace data/privatespace` |
| F74 | Updater, changelog, about, donate | part | todo | `ui/updater data/updater ui/donate data/changelog S:UPDATES S:CHANGELOG S:ABOUT S:DONATE` |
