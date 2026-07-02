# MateriaForge

> All-in-one installer for Final Fantasy game series on Linux.

MateriaForge is the successor to [7thDeck](https://github.com/dotaxis/7thDeck) and [8thDeck](https://github.com/dotaxis/8thDeck), automating the installation and setup of various Final Fantasy mod managers on Linux — now wrapped up nicely in a single application!

---

## Features

- **7th Heaven installation**: downloads, configures, and launches 7th Heaven with no manual setup
- **Junction VIII installation**: downloads, configures, and launches Junction VIII with no manual setup
- **Multi-platform game detection**: supports multiple storefronts out of the box
- **Written in Rust**: fast, reliable, and expandable

---

## Supported Mod Loaders

| Mod Loader | Game | Steam | GOG (Heroic) | GOG (Lutris) | [Discord Support](https://discord.gg/tsunamods-community-277610501721030656) channel |
|------------|------|-------|--------------|--------------|-------------------------|
| **7th Heaven** | Final Fantasy VII (2026) | ✅ | ✅ | 🔜 | #ff7-linux |
| |Final Fantasy VII (2013) | ✅ | N/A | N/A | #ff7-linux |
| **Junction VIII** | Final Fantasy VIII (2013) | ✅ | N/A | N/A | #ff8-linux |
---

## Installation

Pre-built binaries are available on the [Releases](https://github.com/dotaxis/MateriaForge-rs/releases) page.

1. Ensure you have installed any of the supported games and clicked "Play" in the game's launcher at least once. You can close the game once you get to the main menu.

2. Download the latest release, unzip, and run it in a terminal:

```bash
./MateriaForge
```

> **IMPORTANT:** On first launch of 7th Heaven or Junction VIII, click **Save**. Do **NOT** click Reset Defaults.

---

## Options

| Flag | Description |
|------|-------------|
| `-c`, `--canary` | Install pre-release (canary) versions of the chosen mod loader |
| `-d`, `--deck` | Force detection of Steam Deck for controller config option |
| `-y`, `--yes`, `--headless` | Non-interactive mode: answer every prompt with a safe default and never block on input |

---

## Headless / non-interactive mode

The arrow-key menus require an interactive TTY, which makes it impossible to run
MateriaForge over SSH, from CI, or from an automated deploy. Passing `--headless`
(or setting `MF_NONINTERACTIVE=1`) answers every prompt with its default, so the
whole install can run unattended:

```bash
MF_NONINTERACTIVE=1 MF_INSTALL_DIR="$HOME" ./MateriaForge --deck
```

The following environment variables are consulted **only** in headless mode:

| Variable | Effect | Default |
|----------|--------|---------|
| `MF_NONINTERACTIVE` | `1`/`true`/`yes` enables headless mode (same as `--headless`) | off |
| `MF_INSTALL_DIR` | Base directory the mod loader is installed into (`<dir>/<loader>`) | `$HOME` |
| `MF_RUNNER` | Proton runner to use (matched by name or pretty name) | highest detected version |
| `MF_STEAM_SHORTCUT` | `1`/`true`/`yes` to add a Steam shortcut. This fires a `steam://addnonsteamgame` URL that needs a **running Steam client**, so it is skipped by default when headless | off |

In headless mode the desktop shortcut and (on Steam Deck) the controller config
are still created; only the Steam shortcut is opt-in because it cannot work
without an active Steam session.

### Display requirement

The mod loader's installer is a Windows GUI (Inno Setup) program. Even with
`/VERYSILENT` it creates a hidden window, so Wine/Proton needs a **reachable
display** — a purely displayless session (e.g. a bare SSH shell) fails with
`nodrv_CreateWindow ... The graphics driver is missing`. When running over SSH
into a machine with an active graphical session, export that session's display
before launching:

```bash
export DISPLAY=:0
export XAUTHORITY=/run/user/$(id -u)/xauth_XXXXXX   # from the running session
# Proton's Steam Linux Runtime sandbox may not see your Xauthority file;
# allowing local clients avoids an auth failure inside the container:
xhost +local:
MF_NONINTERACTIVE=1 MF_INSTALL_DIR="$HOME" ./MateriaForge --deck
xhost -local:                                        # revert afterwards
```

---

## Configuration (TOML)

MateriaForge generates a `MateriaForge.toml` file in the chosen mod loader installation folder. This file is created automatically during setup, but you can edit it manually to customize behavior.

### Example

```toml
app_id = "3837340"
type = "steam"
steam_dir = "/home/user/.steam/root"
runner = "proton_9"
launch_args = "/launch /quit"

[env]
WINEDEBUG = "+err,+warn,+debugstr"
PROTON_LOG = "1"
MANGOHUD = "1"
```

### Keys

| Key | Description | Default | Required |
|-----|-------------|---------|----------|
| `type` | Game install type: `steam` or `gog` | `steam` | Yes |
| `app_id` | The game's app ID (Steam or GOG) | *(set during install)* | Yes |
| `steam_dir` | Path to Steam installation directory | *(set during install)* | Only for `type = "steam"` |
| `runner` | Proton version override | *(none)* | No |
| `launch_args` | Extra arguments passed to 7th Heaven on launch | *(none)* | No |

### Environment Variables

The `[env]` table lets you set environment variables that are passed to the game runner:

```toml
[env]
WINEDEBUG = "+err,+warn,+debugstr"
```

Any key/value pair under `[env]` will be set as an environment variable when launching the game. `WINEDEBUG` is included by default.

> **Note:** CLI arguments passed directly to the launcher take priority over `launch_args` in the TOML.

---

## Building from Source

You'll need a recent stable [Rust toolchain](https://rustup.rs/).

```bash
git clone https://github.com/dotaxis/MateriaForge-rs
cd MateriaForge-rs
make release
```

The compiled binary will be at `target/release/MateriaForge`.

---

## Related Projects

- [7thDeck](https://github.com/dotaxis/7thDeck) — the 7th Heaven Linux installer this project succeeds
- [8thDeck](https://github.com/dotaxis/8thDeck) — the Junction VIII Linux installer this project succeeds
- [7th Heaven](https://github.com/tsunamods-codes/7th-Heaven) — the FF7 mod loader MateriaForge installs
- [Junction VIII](https://github.com/tsunamods-codes/Junction-VIII) — the FF8 mod loader MateriaForge installs
- [Heroic Games Launcher](https://heroicgameslauncher.com/) — GOG & Epic launcher for Linux
- [lib_game_detector](https://github.com/Rolv-Apneseth/lib_game_detector) — Rust crate used for detecting installed GOG games
- [steamlocate](https://github.com/WilliamVenner/steamlocate-rs) — Rust crate used for parsing Steam libraries

---

## Contributing & Support

- Issues and pull requests are welcome. If you run into problems with a specific game version or platform setup, please open an issue with your distro and `MateriaForge.log`.
- You can find me at the [Tsunamods Discord](https://discord.gg/tsunamods-community-277610501721030656) for quick questions.

---

## Donate

☕ You can [buy me a coffee on Ko-fi](https://ko-fi.com/dotaxis) if you appreciate my work!
