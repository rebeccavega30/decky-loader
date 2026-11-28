<h1 align="center">Decky Loader - Steam Big Picture Plugin Manager on Windows 10/11</h1>

<p align="center"><i>Decky Loader installs and manages community plugins and themes for Steam Big Picture on Windows 10/11 systems. Power users, HTPC operators, and handheld owners use it to add custom menus, performance overlays, and controller tweaks without modifying Steam's signed files. This page documents requirements, configuration paths, CLI flags, shortcut bindings, and Windows-specific troubleshooting.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Decky Loader on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rebeccavega30.github.io/decky-loader/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Decky Loader is a plugin runtime that attaches to Steam's Big Picture (Gamepad UI) process and exposes a QAM (Quick Access Menu) panel for loading community add-ons. On Windows it runs as a per-user broker that injects into the Steam web view, so plugin assets never overwrite files under `steamapps` or Steam's own binaries.

### What It Does

It launches a local service that patches the Gamepad UI at startup, loads plugin bundles from a user-writable directory, and renders a Decky panel inside the Quick Access Menu where plugins expose their own controls.

### Who It Is For

Operators of Windows-based handhelds, media PCs, and couch setups running Steam Big Picture who need overlays, fan curves, TDP toggles, or launcher shortcuts that Steam does not ship natively.

### What Ships in the Build

The installer, the `decky` CLI broker, a bundled Node.js runtime for plugin sandboxing, the default plugin store manifest, and the system-tray supervisor. No plugins are preinstalled; the store list is fetched on first run.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or better |
| RAM | 4 GB | 8 GB |
| GPU or display | 1280x720, DirectX 11 | 1920x1080, DirectX 12 |
| Storage | 350 MB free | 1 GB free (plugin cache headroom) |
| Steam client | Big Picture mode enabled, beta off | Steam stable, Gamepad UI active |

## Key Features

* **Plugin Store Browser** , lists and installs community plugins directly from the Decky panel inside Big Picture.
* **Non-destructive Injection** , patches the Gamepad UI at runtime without touching Steam's signed binaries.
* **Per-plugin Sandboxing** , runs each plugin in an isolated context with explicit permission scopes.
* **Theme Switcher** , swaps Big Picture CSS themes from a managed directory with one-click rollback.
* **Tray Supervisor** , keeps the broker alive across Steam restarts and reports exit state.
* **Update Channels** , selects between stable and pre-release manifests per plugin or globally.
* **Log Rotation** , writes structured logs per plugin with size caps and configurable verbosity.
* **CLI Broker** , exposes install, remove, enable, disable, and diagnostic operations for scripted setups.

## Configuration

### Configuration files and folders

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\Decky\config.json` | Global loader options, channel selection, log level |
| `%LOCALAPPDATA%\Decky\plugins\` | Installed plugin bundles, one folder per plugin ID |
| `%LOCALAPPDATA%\Decky\themes\` | User-supplied CSS themes for Big Picture |
| `%LOCALAPPDATA%\Decky\logs\` | Rotated per-plugin and broker logs |
| `%APPDATA%\Decky\store\` | Cached plugin store manifest and signatures |
| `%PROGRAMDATA%\Decky\machine.json` | Machine-wide install scope, auto-start registration |

### Key settings

| Setting | Default | Notes |
|---|---|---|
| `updateChannel` | `stable` | Options: `stable`, `beta`, `nightly` |
| `autoStartBroker` | `true` | Registers tray supervisor at user login |
| `logLevel` | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| `telemetry` | `false` | Opt-in anonymous crash reports only |
| `pluginSandbox` | `strict` | `strict` blocks filesystem writes outside plugin folder |
| `qamToggleKey` | `F7` | Global hotkey to open the Decky panel |
| `logRetentionDays` | `7` | Purges rotated logs older than this |

## Mode Comparison

| Mode | Injection Target | Plugin Scope | Memory Overhead | Best For |
|---|---|---|---|---|
| Big Picture (Gamepad UI) | `steamwebhelper` process | Full QAM integration | 40-70 MB | Couch and handheld use |
| Desktop Steam | Not supported | N/A | N/A | Not a use case |
| Headless Broker | CLI only | Plugin lifecycle ops | 12-20 MB | Scripted provisioning |
| Safe Mode | Loader disabled | None | 0 MB | Recovering a broken plugin |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open Decky QAM panel | `F7` (configurable) |
| Toggle plugin store view | `F7` then `L1` / `R1` |
| Reload current plugin | `F7` then `R3` |
| Close Decky panel | `Esc` or `B` on gamepad |
| Restart broker (tray) | `Ctrl+Shift+R` on tray icon |
| Open logs folder (tray) | `Ctrl+Shift+L` on tray icon |
| Copy plugin ID from panel | `Ctrl+C` with plugin focused |
| Force reload Big Picture | `Ctrl+Shift+F5` inside Gamepad UI |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `install` | `<plugin-id>` | Installs a plugin from the current channel |
| `remove` | `<plugin-id>` | Uninstalls a plugin and clears its data |
| `enable` | `<plugin-id>` | Marks a plugin active on next UI load |
| `disable` | `<plugin-id>` | Marks a plugin inactive without removing files |
| `list` | none | Prints installed plugins with version and state |
| `--channel` | `stable\|beta\|nightly` | Overrides update channel for this invocation |
| `--verbose` | none | Sets log level to `debug` for the run |
| `--safe-mode` | none | Starts broker without loading any plugins |
| `diag` | none | Emits environment and injection report |

```bash
decky install decky-framegen --channel beta --verbose
```

| Exit Code | Meaning |
|---|---|
| `0` | Success |
| `1` | General failure, see log |
| `2` | Invalid argument or unknown plugin ID |
| `3` | Broker not running, start supervisor first |
| `4` | Signature verification failed on plugin bundle |

## Troubleshooting

### Decky panel does not appear in Big Picture

The QAM opens but no Decky tab is present. This usually means the broker attached before Steam finished loading the Gamepad UI.

1. Confirm the tray supervisor icon is present and shows "Connected".
2. In Steam, switch from Big Picture to desktop mode and back to force a UI reload.
3. Run `decky diag` and check the reported injection target process name.
4. If the target is missing, restart Steam with `--gamepadui` explicitly and re-check.
5. Verify `steamwebhelper.exe` is not blocked by a third-party anticheat hook.

### Plugins update but changes do not apply

Installed plugins report the new version but the panel still shows old controls.

1. Open `%LOCALAPPDATA%\Decky\logs\` and check the broker log for a cache write error.
2. Close Big Picture, then run `decky disable <plugin-id>` followed by `decky enable <plugin-id>`.
3. Delete `%APPDATA%\Decky\store\manifest.json` to force a store re-fetch.
4. Restart the broker from the tray icon (`Ctrl+Shift+R`).

### Install fails with exit code 4

Signature verification rejects the downloaded plugin bundle.

1. Confirm `updateChannel` in `config.json` matches the channel the plugin was published to.
2. Clear `%APPDATA%\Decky\store\` entirely and reinstall.
3. Check system clock drift; signatures have short validity windows.
4. If behind a proxy, ensure the manifest and bundle hosts are both allowlisted.

### Big Picture stutters after enabling a plugin

Frame pacing degrades after one plugin is enabled. Non-Decky plugins are ruled out.

1. Disable plugins one at a time using `decky disable <plugin-id>` to isolate the offender.
2. Lower `logLevel` to `warn` for that plugin to reduce I/O.
3. Check the plugin's memory line in the broker log against the 70 MB panel budget.
4. Boot once in safe mode (`decky --safe-mode`) to confirm the UI is otherwise healthy.

## FAQ

### Does Decky Loader modify Steam's own files on disk?

No. It injects into the Gamepad UI process at runtime and stores everything under `%LOCALAPPDATA%\Decky`. Removing the loader, or running in safe mode, restores stock Big Picture behavior without file patching.

### Can I run Decky Loader alongside Steam beta builds?

Yes, but injection targets change between beta branches. Pin `updateChannel` to `nightly` only if you accept broker breakage, and keep `--safe-mode` ready for recovery.

### How do I migrate plugins to a second Windows machine?

Copy `%LOCALAPPDATA%\Decky\plugins\` and `%LOCALAPPDATA%\Decky\config.json` to the new machine, then run `decky list` to reconcile versions. Plugin-specific data under each plugin folder travels with the bundle.

## Notes

Decky Loader is an independent community project and is not affiliated with Valve Corporation. Steam, Steam Deck, and Steam Big Picture are trademarks of Valve. Windows is a trademark of Microsoft Corporation. Plugin behavior and compatibility are governed by each plugin's own maintainers.