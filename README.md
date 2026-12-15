<div align="center">

<img src="docs/logo.png" alt="Flash Logo" width="136" height="136" />

# Flash

**Minimalist 100% Rust GTK4 Ephemeral Text Editor, 11 Visual Themes & Toggleable Vim Mode**

[![Version](https://img.shields.io/badge/version-1.0.0-525864?style=for-the-badge)](https://github.com/Zanwer-T/Flash/releases/latest)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-3b4252?style=for-the-badge)](#cross-platform-installers-v100)
[![Themes](https://img.shields.io/badge/themes-11%20Built--In-6e7684?style=for-the-badge)](#11-built-in-themes-live-visual-preview-in-preferences)
[![License](https://img.shields.io/badge/license-GPL--3.0%2B-2b313c?style=for-the-badge)](LICENSE)

[**⬇ Download Installers**](https://github.com/Zanwer-T/Flash/releases/latest) · [**🌐 Live Website & Theme Studio**](https://zanwer-t.github.io/Flash/) · [**🎨 Theme Matrix**](#11-built-in-themes-live-visual-preview-in-preferences) · [**⌨️ Keyboard Shortcuts**](#keyboard-shortcuts) · [**🛠 Build from Source**](#building-from-source)

</div>

---

## Overview

**Flash** is a fast, distraction-free ephemeral text editor written in **Rust** (`gtk4-rs`, `libadwaita-rs`, `sourceview5-rs`, `libspelling`), evolved from **GNOME Buffer** and re-engineered with a clean **grey & milky-white Flash Grenade identity**. Built for instant scratchpad notes, code snippets, and focused writing with zero UI clutter, Flash delivers:

- **Toggleable Native Vim Mode (`Ctrl+Alt+V` / Preferences / Menu / Bottom `Exit Vim` Pill)**: Turn modal Vim editing ON or OFF instantaneously via `GtkSourceVimIMContext` with zero interference when off. Supports **Normal**, **Insert**, **Visual**, **Replace**, counts, motions, text objects, and Ex commands (`:w`, `:q`, `:wq`, `:set number`, `:theme <name>`).
- **Signature Grey & Milky-White Flash Grenade Identity**: Custom scalable M84 flashbang over shredded milky-white paper icon (`org.flash.Editor.svg`, multi-size Windows `.ico`, Retina macOS `.icns`) paired with the default `#FAF9F6` / `#EDEEF0` **Flash Grenade** workspace theme.
- **11 Built-In Themes with Visual Theme Studio in Preferences (`Ctrl+,`)**: Features a live syntax-highlighted `GtkSourceView` Markdown preview card directly above a 4-column `GtkSourceStyleSchemePreview` grid — **Flash Grenade** plus all **Top 10 Developer Themes** (*One Dark Pro*, *Dracula*, *Tokyo Night*, *Catppuccin Mocha*, *GitHub Light*, *GitHub Dark*, *Gruvbox Dark*, *Nord*, *Monokai Pro*, *Solarized Dark*).
- **Full-Width Draggable Top Bar & Minimalist Canvas**: Grab anywhere across the uncluttered top bar to reposition or double-click maximize the window, keeping your writing space open and distraction-free.
- **Smart Lists, Inline Spellcheck & Typography Controls**: Automatic continuation for bullet and numbered lists, live inline Hunspell spellchecking, customizable monospace/proportional typography, smooth persistent font zoom (`Ctrl+Scroll` / `Ctrl++` / `Ctrl+-` / `Ctrl+0`, 6–52pt), and tunable line length (`Ctrl+↑` / `Ctrl+↓`).
- **Ephemeral Zero-Friction Flow with Emergency Snapshots**: Capture thoughts immediately without save-dialog interruptions while optional automatic recovery snapshots safely keep your last 10 closed buffers.
- **Standalone Multi-Platform Installers**: Single-file Windows 11 DWM Desktop Acrylic `.exe` wizard (zero missing DLLs), Linux `.run` GUI & `.deb`/`.rpm` packager, and macOS `.command` wizard with `.app`/`.pkg`/`.dmg` support.

---

## Cross-Platform Installers (v1.0.0)

Every platform ships with the **v1.0.0** Rust build (grey & milky-white Flash Grenade identity, all 11 full-syntax themes with live visual Preferences cards, toggleable Vim Mode), matching **grey & milky-white Graphical Setup Wizard**, and dedicated **Uninstaller**:

| Operating System | Installer Package | Architecture & Package Formats | Direct Download |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11** | `Flash-Setup.exe` | `x64` standalone grey & milky-white WPF DWM Desktop Acrylic Setup Wizard + `Uninstall-Flash.exe` (bundles `flash.exe` + all 69 runtime DLLs, Current User or All Users scope, `.txt/.md/.log/.ini` associations, PATH, silent `/S` CLI) | [**⬇ Download `.exe` (33.8 MB)**](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-Setup.exe) |
| **Linux** | `Flash-Linux-Installer.run` | Grey & milky-white Graphical Setup Wizard supporting rootless `~/.local` install + `flash-uninstall` **or** automatic native **`.deb`** (Ubuntu/Debian) & **`.rpm`** (Fedora/RHEL/openSUSE) package build & install | [**⬇ Download `.run` (1.2 MB)**](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-Linux-Installer.run) |
| **macOS** | `Flash-macOS-Installer.command` | Finder double-clickable grey & milky-white Setup Wizard for **Apple Silicon (`arm64`)** & **Intel (`x86_64`)** — installs `Flash.app` with Retina `.icns`, or exports native **`.pkg`** & **`.dmg`** | [**⬇ Download `.command` (1.2 MB)**](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-macOS-Installer.command) |

### Quick Install Commands

<details>
<summary><strong>Windows (GUI or Silent CLI)</strong></summary>

Double-click `Flash-Setup.exe` to launch the grey & milky-white DWM Acrylic wizard, or run silently from PowerShell / CMD:

```powershell
# Default per-user silent install (%LOCALAPPDATA%\Programs\Flash)
.\Flash-Setup.exe /S

# System-wide install with file associations and PATH registration
.\Flash-Setup.exe /S /ALLUSERS /ASSOC /ADDPATH

# Silent uninstall
& "$env:LOCALAPPDATA\Programs\Flash\Uninstall-Flash.exe" /S
```
</details>

<details>
<summary><strong>Linux (GUI Setup Wizard, .deb, or .rpm)</strong></summary>

```bash
chmod +x Flash-Linux-Installer.run

# Launch the Graphical Setup Wizard (rootless ~/.local or system-wide)
./Flash-Linux-Installer.run

# Or build standalone native .deb (Debian/Ubuntu) & .rpm (Fedora/RHEL/openSUSE) packages
./Flash-Linux-Installer.run --build-packages
```
</details>

<details>
<summary><strong>macOS (Finder GUI Wizard, .app, .pkg, or .dmg)</strong></summary>

Double-click `Flash-macOS-Installer.command` in **Finder**, or run from Terminal:

```bash
chmod +x Flash-macOS-Installer.command

# Launch the macOS Setup Wizard (/Applications or ~/Applications)
./Flash-macOS-Installer.command

# Or export standalone Flash.pkg Wizard & Flash.dmg Disk Image
./Flash-macOS-Installer.command --build-pkg-dmg
```
</details>

---

## Application Highlights

| Flash Grenade — Milky-White Canvas & Draggable Top Bar | One Dark Pro — Toggleable Modal Vim Mode |
| :---: | :---: |
| ![Flash Grenade Milky-White Editor](docs/showcase_light.png) | ![Flash One Dark Pro Vim Mode](docs/showcase_dark.png) |
| **Visual Theme Picker in Preferences (11 Schemes)** | **Windows 11 DWM Desktop Acrylic Setup Wizard (v1.0.0)** |
| ![Flash Preferences Visual Theme Picker](docs/showcase_preferences.png) | ![Flash Setup Windows 11 Acrylic Wizard](docs/showcase_installer.png) |

---

## 11 Built-In Themes (Live Visual Preview in Preferences)

- **Visual Theme Studio (`Ctrl+,` → Appearance)**: Inspect syntax colors live inside the embedded Markdown `GtkSourceView` preview card and click any of the **11 `GtkSourceStyleSchemePreview` cards** to recolor the editor, headerbar, search highlights, and Vim pill instantaneously.
- **Ex Command Switching (Vim Mode)**: Run `:theme <id>` (e.g., `:theme dracula`, `:theme flash-grenade`, `:theme tokyo-night`) directly from the Vim command line.

| Group | Theme Names | Palette Style | Live Preview Card in Preferences |
| :--- | :--- | :---: | :---: |
| **Signature Theme (1)** | **Flash Grenade** (Milky-White `#FAF9F6`, Cool Grey `#EDEEF0`, Slate `#525864`) | Light | Yes |
| **Top 10 Developer Themes (2–11)** | **One Dark Pro**, **Dracula**, **Tokyo Night**, **Catppuccin Mocha**, **GitHub Light**, **GitHub Dark**, **Gruvbox Dark**, **Nord**, **Monokai Pro**, **Solarized Dark** | Dark & Light | Yes |

---

## Keyboard Shortcuts

| Action | Shortcut | Action | Shortcut |
| :--- | :--- | :--- | :--- |
| **Toggle Vim Mode (ON / OFF)** | `Ctrl + Alt + V` | **Preferences & Theme Studio** | `Ctrl + ,` |
| **New Flash Window** | `Ctrl + N` | **New From Clipboard** | `Ctrl + Shift + V` |
| **Find / Replace** | `Ctrl + F` / `Ctrl + H` | **Next / Previous Match** | `Ctrl + G` / `Ctrl + Shift + G` |
| **Zoom In / Out** | `Ctrl + Scroll` / `Ctrl + +` / `-` | **Reset Zoom** | `Ctrl + 0` |
| **Tune Line Length** | `Ctrl + ↑` / `Ctrl + ↓` | **Toggle Line Length Limit** | `Ctrl + Shift + L` |
| **Open Menu** | `F10` | **Fullscreen / Close / Quit** | `F11` / `Ctrl + W` / `Ctrl + Q` |

---

## Building from Source

### 1. Compiling the Native Rust Executable (`flash` / `flash.exe`)
Flash requires **Rust / Cargo**, **GTK4**, **Libadwaita**, **GtkSourceView 5**, **libspelling**, and **`blueprint-compiler`** (available via MSYS2 UCRT64 on Windows, native distro packages on Linux, or Homebrew on macOS):

```bash
cargo build --release
```

### 2. Rebuilding Icons & Cross-Platform Installers
- **Regenerate SVG → PNG / ICO / ICNS Assets**:
  ```powershell
  python .\installer\generate-icons.py
  ```
- **Windows (`.exe` DWM Acrylic Setup + cross-platform `.run` & `.command` wizards)**:
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\stage-bundle.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\build-installer.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\build-cross-installers.ps1
  ```
- **Linux Native `.deb` & `.rpm` Packages**:
  ```bash
  ./installer/linux/build-linux-packages.sh
  ```
- **macOS Native `.app`, `.pkg` Wizard & `.dmg` Disk Image**:
  ```bash
  ./installer/macos/build-macos-packages.sh
  ```
- **GitHub Actions Multi-OS CI**: [`.github/workflows/build-all-installers.yml`](.github/workflows/build-all-installers.yml) builds Windows, Linux, and macOS packages automatically on tag push or manual dispatch.

---

## Repository Structure

```text
├── src/                  # Pure Rust GTK4 / Libadwaita / GtkSourceView 5 source (themes.rs, application.rs, window/)
├── data/                 # Blueprint UI (.blp), 11 full-syntax GtkSourceView 5 XML schemes, GSettings & scalable icons
├── pixmaps/              # M84 flashbang shredded-paper vector (.svg), desktop (.png), Windows (.ico) & macOS (.icns)
├── docs/                 # Dark-obsidian & milky-white glassmorphism GitHub Pages showcase & visual highlights
├── macos/                # macOS .app bundle Info.plist template & launcher configuration
├── po/                   # Localization files & translation catalogs
└── installer/            # Windows WPF Acrylic Setup/Uninstaller (.cs), Linux (.run/.deb/.rpm) & macOS (.command/.pkg/.dmg)
```

---

## License

**Flash** is free software distributed under the terms of the **[GNU General Public License v3.0 or later (GPL-3.0-or-later)](LICENSE)**.  
Original application heritage: [GNOME Buffer](https://gitlab.gnome.org/cheywood/buffer) by Chris Heywood.
