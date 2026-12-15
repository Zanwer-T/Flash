<p align="center">
  <img src="docs/logo.svg" alt="Flash Logo" width="128" height="128" />
</p>

<h1 align="center">Flash</h1>

<p align="center">
  <strong>Fast, minimalist ephemeral text editor built in Rust with GTK4, Libadwaita, and GtkSourceView 5.</strong><br/>
  Milky-white Flash Grenade identity • 11 built-in themes with visual preview cards • Toggleable Vim Mode • Windows, Linux &amp; macOS installers.
</p>

<p align="center">
  <a href="https://zanwer-t.github.io/Flash/"><strong>🌐 Live Website &amp; Interactive Theme Studio</strong></a> ·
  <a href="https://github.com/Zanwer-T/Flash/releases/latest"><strong>⬇ Download Latest Release (v1.0.0)</strong></a>
</p>

---

## Downloads (v1.0.0)

| Platform | Installer | Highlights |
|---|---|---|
| **Windows 10/11 (x64)** | [Flash-Setup.exe](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-Setup.exe) | Single-file Grey & Milky White DWM Desktop Acrylic Setup Wizard + `Uninstall-Flash.exe` (self-contained, zero external dependencies, silent `/S` CLI) |
| **Linux (GUI / `.deb` / `.rpm`)** | [Flash-Linux-Installer.run](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-Linux-Installer.run) | Self-extracting Graphical Setup Wizard + `flash-uninstall` + `--build-packages` for native `.deb` & `.rpm` |
| **macOS (Apple Silicon & Intel)** | [Flash-macOS-Installer.command](https://github.com/Zanwer-T/Flash/releases/latest/download/Flash-macOS-Installer.command) | Finder double-clickable Setup Wizard + `--build-pkg-dmg` for self-contained `Flash.app`, `.pkg` & `.dmg` |

## Features
- **Milky-White Flash Grenade Identity**: Custom scalable SVG, multi-resolution Windows `.ico` (16–256px), and macOS Retina `.icns` logo featuring the M84 flashbang over shredded milky-white paper.
- **11 Curated Themes with Live Preferences Preview**: Signature **Flash Grenade** grey & milky-white theme plus the top 10 most-used developer themes (**One Dark Pro**, **Dracula**, **Tokyo Night**, **Catppuccin Mocha**, **GitHub Light**, **GitHub Dark**, **Gruvbox Dark**, **Nord**, **Monokai Pro**, **Solarized Dark**) — displayed in Preferences with a live syntax-highlighted code preview card and `GtkSourceStyleSchemePreview` cards.
- **Toggleable Vim Mode**: Built on native `GtkSourceVimIMContext` (Normal, Insert, Visual, Replace, Ex commands like `:w`, `:q`, `:wq`, `:theme <name>`, `:set number`), toggled anytime via **`Ctrl+Alt+V`**, Preferences, the top-right menu popover, or the bottom status bar **Exit Vim** button.
- **Clean, Full-Width Draggable Top Bar**: Minimal distraction-free canvas with full-width window drag/double-click maximize, smart list continuation, instant Search & Replace (`Ctrl+F` / `Ctrl+H`), font size & line length tuning, spellcheck, and optional emergency recovery snapshots.

## Essential Shortcuts

| Action | Shortcut |
|---|---|
| Toggle Vim Mode | `Ctrl + Alt + V` |
| Preferences & Theme Studio | `Ctrl + ,` |
| New Window / From Clipboard | `Ctrl + N` / `Ctrl + Shift + V` |
| Find / Replace | `Ctrl + F` / `Ctrl + H` |
| Zoom In / Out / Reset | `Ctrl + +` / `Ctrl + -` / `Ctrl + 0` |
| Tune Line Length | `Ctrl + ↑` / `Ctrl + ↓` |
| Fullscreen | `F11` |

## Building from Source

```bash
cargo build --release
```

Requires GTK4, Libadwaita, GtkSourceView 5, libspelling, and `blueprint-compiler`. See [installer/README.md](installer/README.md) for Windows, Linux, and macOS packaging scripts.

## License

GNU General Public License v3.0 or later ([LICENSE](LICENSE)) — based on GNOME Buffer by Chris Heywood.
