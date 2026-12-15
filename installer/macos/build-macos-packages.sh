#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Native macOS App Bundle (Flash.app), Graphical Setup Wizard (.pkg), and Disk Image (.dmg) Builder
# Supports Apple Silicon (arm64 /opt/homebrew) and Intel (x86_64 /usr/local).
set -euo pipefail

if [ "$(uname -s)" != "Darwin" ]; then
  echo "Error: macOS .app, .pkg, and .dmg installers must be built on macOS." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DIST_DIR="$REPO_ROOT/dist"
WORK_DIR="$REPO_ROOT/build/macos-pkg-work"
APP_TITLE="Flash"
APP_VER="1.0.0"
ARCH="$(uname -m)"

INSTALL_DEPS=0
for arg in "$@"; do
  case "$arg" in
    --install-deps) INSTALL_DEPS=1 ;;
  esac
done

export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

if [ "$INSTALL_DEPS" -eq 1 ]; then
  if ! command -v brew >/dev/null 2>&1; then
    echo "Error: Homebrew is required (https://brew.sh)." >&2
    exit 1
  fi
  brew install pkg-config gettext blueprint-compiler gtk4 libadwaita gtksourceview5 libspelling librsvg adwaita-icon-theme dylibbundler
fi

BREW_PREFIX="$(brew --prefix 2>/dev/null || echo /opt/homebrew)"
export PATH="$BREW_PREFIX/bin:$BREW_PREFIX/opt/gettext/bin:$PATH"
export PKG_CONFIG_PATH="$BREW_PREFIX/lib/pkgconfig:$BREW_PREFIX/share/pkgconfig:${PKG_CONFIG_PATH:-}"
export GETTEXT_DIR="$BREW_PREFIX/opt/gettext"

rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR" "$DIST_DIR"

echo "==> 1. Compiling Flash native macOS binary ($ARCH)..."
(cd "$REPO_ROOT" && cargo build --release)

APP_BUNDLE="$WORK_DIR/${APP_TITLE}.app"
CONTENTS="$APP_BUNDLE/Contents"
MACOS_BIN="$CONTENTS/MacOS"
RES_DIR="$CONTENTS/Resources"
LIBS_DIR="$CONTENTS/libs"

mkdir -p "$MACOS_BIN" "$RES_DIR/share/glib-2.0/schemas" "$RES_DIR/share/gtksourceview-5/styles" "$RES_DIR/share/icons/hicolor/scalable/apps" "$LIBS_DIR"

install -m 0755 "$REPO_ROOT/target/release/flash" "$MACOS_BIN/flash"
install -m 0755 "$REPO_ROOT/macos/flash.sh" "$MACOS_BIN/flash.sh"
sed -e "s|@VERSION@|$APP_VER|g" "$REPO_ROOT/macos/Info.plist.in" > "$CONTENTS/Info.plist"
cp -f "$REPO_ROOT/pixmaps/flash.icns" "$RES_DIR/flash.icns"
cp -f "$REPO_ROOT/data/gtksourceview-5/styles/"*.xml "$RES_DIR/share/gtksourceview-5/styles/"
cp -f "$REPO_ROOT/data/icons/hicolor/scalable/apps/org.flash.Editor.svg" "$RES_DIR/share/icons/hicolor/scalable/apps/org.flash.Editor.svg"

# Schemas & icons
if [ -d "$BREW_PREFIX/share/glib-2.0/schemas" ]; then
  cp -f "$BREW_PREFIX/share/glib-2.0/schemas/org.gtk.gtk4."*.xml "$RES_DIR/share/glib-2.0/schemas/" 2>/dev/null || true
fi
cp -f "$REPO_ROOT/data/org.flash.Editor.gschema.xml" "$RES_DIR/share/glib-2.0/schemas/"
glib-compile-schemas "$RES_DIR/share/glib-2.0/schemas"

if [ -d "$BREW_PREFIX/share/icons/Adwaita" ]; then
  cp -R "$BREW_PREFIX/share/icons/Adwaita" "$RES_DIR/share/icons/" || true
fi

if command -v dylibbundler >/dev/null 2>&1; then
  echo "==> 2. Bundling GTK4 / Libadwaita / GtkSourceView5 dylibs into Flash.app..."
  dylibbundler -od -b \
    -x "$MACOS_BIN/flash" \
    -d "$LIBS_DIR" \
    -p "@executable_path/../libs/" >/dev/null || true
fi

codesign --force --deep --sign - "$APP_BUNDLE"

echo "==> 3. Building macOS Graphical Setup Wizard (.pkg)..."
PKG_RES="$WORK_DIR/pkg-resources"
PKG_ROOT="$WORK_DIR/pkg-root/Applications"
mkdir -p "$PKG_RES" "$PKG_ROOT"
cp -R "$APP_BUNDLE" "$PKG_ROOT/"

cat > "$PKG_RES/welcome.html" <<'EOF'
<!DOCTYPE html>
<html><body style="font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;color:#1e2128;">
<h2 style="color:#525864;">Welcome to Flash (v1.0.0)</h2>
<p>This wizard installs <strong>Flash.app</strong> — a fast, milky-white ephemeral text editor built in Rust with GTK4 &amp; Libadwaita — into your Applications folder.</p>
<ul>
  <li>Signature milky-white <strong>Flash Grenade</strong> theme + top 10 most-used editor themes</li>
  <li>Instant toggleable <strong>Vim Mode</strong> (Ctrl+Alt+V, Preferences, or status bar)</li>
  <li>Smart list formatting, search &amp; replace, spellcheck, and optional emergency recovery saves</li>
</ul>
</body></html>
EOF

cat > "$PKG_RES/conclusion.html" <<'EOF'
<!DOCTYPE html>
<html><body style="font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;color:#1e2128;">
<h2 style="color:#525864;">Flash is Ready!</h2>
<p>Launch <strong>Flash</strong> anytime from <strong>Applications</strong> or Spotlight. Open Preferences with <strong>Ctrl+,</strong> to choose from all 11 themes or press <strong>Ctrl+Alt+V</strong> to toggle Vim Mode.</p>
</body></html>
EOF

cp -f "$REPO_ROOT/LICENSE" "$PKG_RES/LICENSE.txt"
cp -f "$REPO_ROOT/installer/flash.png" "$PKG_RES/background.png"

COMP_PKG="$WORK_DIR/component.pkg"
pkgbuild \
  --root "$WORK_DIR/pkg-root" \
  --identifier "org.flash.Editor.pkg" \
  --version "$APP_VER" \
  --install-location "/" \
  "$COMP_PKG"

DIST_XML="$WORK_DIR/distribution.xml"
cat > "$DIST_XML" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>Flash $APP_VER</title>
    <welcome file="welcome.html" mime-type="text/html"/>
    <license file="LICENSE.txt" mime-type="text/plain"/>
    <conclusion file="conclusion.html" mime-type="text/html"/>
    <background file="background.png" alignment="bottomleft" scaling="none"/>
    <options customize="never" require-scripts="false" hostArchitectures="x86_64,arm64"/>
    <domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="true"/>
    <choices-outline>
        <line choice="default"><line choice="org.flash.Editor"/></line>
    </choices-outline>
    <choice id="default"/>
    <choice id="org.flash.Editor" visible="false">
        <pkg-ref id="org.flash.Editor.pkg"/>
    </choice>
    <pkg-ref id="org.flash.Editor.pkg" version="$APP_VER" onConclusion="none">component.pkg</pkg-ref>
</installer-gui-script>
EOF

PKG_OUT="$DIST_DIR/${APP_TITLE}-${APP_VER}-macOS-${ARCH}.pkg"
productbuild \
  --distribution "$DIST_XML" \
  --resources "$PKG_RES" \
  --package-path "$WORK_DIR" \
  "$PKG_OUT"
echo "    Created macOS Wizard Installer (.pkg): $PKG_OUT"

echo "==> 4. Building macOS Disk Image (.dmg)..."
DMG_STAGE="$WORK_DIR/dmg-stage"
mkdir -p "$DMG_STAGE"
cp -R "$APP_BUNDLE" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"
cp -f "$REPO_ROOT/pixmaps/flash.icns" "$DMG_STAGE/.VolumeIcon.icns"

DMG_OUT="$DIST_DIR/${APP_TITLE}-${APP_VER}-macOS-${ARCH}.dmg"
rm -f "$DMG_OUT"
hdiutil create -volname "$APP_TITLE" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_OUT" >/dev/null
echo "    Created macOS Disk Image (.dmg): $DMG_OUT"

rm -rf "$WORK_DIR"
echo "==> macOS Packaging Complete! Output in: $DIST_DIR"
