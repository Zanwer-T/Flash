# Flash Multi-Platform Installers (Windows, Linux & macOS)

Milky-White & Flashbang-Gold Glassmorphism Setup Wizards, native OS package builders, and graphical uninstallers for **Flash v1.0.0**.

## Generated Installers (`dist/`)

- **Windows (x64)**: `dist/Flash-Setup.exe`
  - Standalone 64-bit Glassmorphism WPF + Windows 11 DWM Acrylic Setup Wizard & `Uninstall-Flash.exe` with solid LZX:21 embedded GTK4 / Libadwaita / GtkSourceView 5 / libspelling runtime, milky-white Flash Grenade icon, **Flash Grenade** + Top 10 editor themes, toggleable **Vim Mode** (`Ctrl+Alt+V`), and English spellcheck dictionaries.
- **Linux (Graphical Wizard + `.deb` / `.rpm`)**: `dist/Flash-Linux-Installer.run`
  - Self-extracting graphical Setup Wizard (Tkinter / GTK + headless `--silent` CLI) and `flash-uninstall` uninstaller.
  - Supports **Current User (`~/.local`)** installation without root or **System-Wide Native Package (`.deb` / `.rpm`)** build & install.
  - Emit standalone `.deb` and `.rpm` packages directly via `./Flash-Linux-Installer.run --build-packages` or `./installer/linux/build-linux-packages.sh --install-deps`.
- **macOS (Apple Silicon & Intel Graphical Wizard + `.app` / `.pkg` / `.dmg`)**: `dist/Flash-macOS-Installer.command`
  - Double-clickable macOS Finder Graphical Setup Wizard (Tkinter + Cocoa `osascript` fallback) and `Uninstall Flash.command`.
  - Builds and ad-hoc signs `Flash.app` with Retina `flash.icns`, all 11 themes, and Vim mode into `/Applications` or `~/Applications`.
  - Export native macOS `.pkg` Graphical Setup Wizard and `.dmg` Disk Image via `./Flash-macOS-Installer.command --build-pkg-dmg` or `./installer/macos/build-macos-packages.sh --install-deps`.

---

## Building All Installers

### 1. From Windows (Builds Windows `.exe` + Self-Extracting Linux `.run` & macOS `.command`)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\build-installer.ps1 -Restage
powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\build-cross-installers.ps1
```

### 2. Native Linux `.deb` & `.rpm` Packages (Debian/Ubuntu or Fedora/RHEL/openSUSE)

```bash
chmod +x installer/linux/build-linux-packages.sh
./installer/linux/build-linux-packages.sh --install-deps
```

### 3. Native macOS `.app`, `.pkg` & `.dmg` Packages (macOS arm64 / x86_64)

```bash
chmod +x installer/macos/build-macos-packages.sh
./installer/macos/build-macos-packages.sh --install-deps
```

### 4. Automated Multi-OS CI Builds (GitHub Actions)

`.github/workflows/build-all-installers.yml` builds native Windows `.exe`, Linux `.deb`/`.rpm`/`.run`, and macOS `.pkg`/`.dmg`/`.command` artifacts in parallel.
