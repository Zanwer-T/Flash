#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Native Linux Binary Package Builder for Flash (.deb for Debian/Ubuntu & .rpm for Fedora/RHEL/openSUSE)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DIST_DIR="$REPO_ROOT/dist"
WORK_DIR="$REPO_ROOT/build/linux-pkg-work"
APP_NAME="flash"
APP_VER="1.0.0"
APP_REL="1"

INSTALL_DEPS=0
for arg in "$@"; do
  case "$arg" in
    --install-deps) INSTALL_DEPS=1 ;;
  esac
done

export PATH="$HOME/.cargo/bin:$PATH"

if [ "$INSTALL_DEPS" -eq 1 ]; then
  if command -v apt-get >/dev/null 2>&1; then
    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config gettext blueprint-compiler \
      libgtk-4-dev libadwaita-1-dev libgtksourceview-5-dev libspelling-1-dev \
      librsvg2-bin libglib2.0-dev-bin dpkg-dev rpm
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y gcc pkgconf-pkg-config gettext blueprint-compiler \
      gtk4-devel libadwaita-devel gtksourceview5-devel libspelling-devel \
      librsvg2-tools glib2-devel rpm-build dpkg
  fi
fi

for tool in cargo pkg-config blueprint-compiler glib-compile-resources glib-compile-schemas; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Error: required build tool '$tool' not found. Run with --install-deps first." >&2
    exit 1
  fi
done

rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR" "$DIST_DIR"

echo "==> 1. Compiling Flash native Linux binary (Rust release)..."
(cd "$REPO_ROOT" && cargo build --release)

STAGE_DIR="$WORK_DIR/stage"
mkdir -p \
  "$STAGE_DIR/usr/bin" \
  "$STAGE_DIR/usr/share/applications" \
  "$STAGE_DIR/usr/share/metainfo" \
  "$STAGE_DIR/usr/share/glib-2.0/schemas" \
  "$STAGE_DIR/usr/share/gtksourceview-5/styles" \
  "$STAGE_DIR/usr/share/icons/hicolor/scalable/apps" \
  "$STAGE_DIR/usr/share/icons/hicolor/symbolic/apps" \
  "$STAGE_DIR/usr/share/licenses/flash"

install -m 0755 "$REPO_ROOT/target/release/flash" "$STAGE_DIR/usr/bin/flash"
install -m 0644 "$REPO_ROOT/data/org.flash.Editor.desktop" "$STAGE_DIR/usr/share/applications/org.flash.Editor.desktop"
install -m 0644 "$REPO_ROOT/data/org.flash.Editor.metainfo.xml" "$STAGE_DIR/usr/share/metainfo/org.flash.Editor.metainfo.xml"
install -m 0644 "$REPO_ROOT/data/org.flash.Editor.gschema.xml" "$STAGE_DIR/usr/share/glib-2.0/schemas/org.flash.Editor.gschema.xml"
install -m 0644 "$REPO_ROOT/data/gtksourceview-5/styles/"*.xml "$STAGE_DIR/usr/share/gtksourceview-5/styles/"
install -m 0644 "$REPO_ROOT/data/icons/hicolor/scalable/apps/org.flash.Editor.svg" "$STAGE_DIR/usr/share/icons/hicolor/scalable/apps/org.flash.Editor.svg"
install -m 0644 "$REPO_ROOT/data/icons/hicolor/symbolic/apps/org.flash.Editor-symbolic.svg" "$STAGE_DIR/usr/share/icons/hicolor/symbolic/apps/org.flash.Editor-symbolic.svg"
install -m 0644 "$REPO_ROOT/LICENSE" "$STAGE_DIR/usr/share/licenses/flash/LICENSE"

for sz in 16 32 48 128 256; do
  ICON_DIR="$STAGE_DIR/usr/share/icons/hicolor/${sz}x${sz}/apps"
  mkdir -p "$ICON_DIR"
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w "$sz" -h "$sz" "$REPO_ROOT/data/icons/hicolor/scalable/apps/org.flash.Editor.svg" -o "$ICON_DIR/org.flash.Editor.png"
  elif [ -f "$REPO_ROOT/pixmaps/flash.png" ]; then
    cp -f "$REPO_ROOT/pixmaps/flash.png" "$ICON_DIR/org.flash.Editor.png"
  fi
done

if command -v msgfmt >/dev/null 2>&1 && [ -d "$REPO_ROOT/po" ]; then
  for po in "$REPO_ROOT/po/"*.po; do
    [ -f "$po" ] || continue
    lang="$(basename "$po" .po)"
    mkdir -p "$STAGE_DIR/usr/share/locale/$lang/LC_MESSAGES"
    msgfmt -o "$STAGE_DIR/usr/share/locale/$lang/LC_MESSAGES/flash.mo" "$po" || true
  done
fi

UNAME_M="$(uname -m)"
case "$UNAME_M" in
  x86_64|amd64) DEB_ARCH="amd64"; RPM_ARCH="x86_64" ;;
  aarch64|arm64) DEB_ARCH="arm64"; RPM_ARCH="aarch64" ;;
  *) DEB_ARCH="$UNAME_M"; RPM_ARCH="$UNAME_M" ;;
esac

if command -v dpkg-deb >/dev/null 2>&1; then
  echo "==> 2. Building Debian/Ubuntu .deb package ($DEB_ARCH)..."
  DEB_ROOT="$WORK_DIR/deb-root"
  cp -a "$STAGE_DIR" "$DEB_ROOT"
  mkdir -p "$DEB_ROOT/DEBIAN"
  INSTALLED_KB="$(du -sk "$DEB_ROOT/usr" | awk '{print $1}')"
  cat > "$DEB_ROOT/DEBIAN/control" <<EOF
Package: $APP_NAME
Version: ${APP_VER}-${APP_REL}
Section: editors
Priority: optional
Architecture: $DEB_ARCH
Installed-Size: $INSTALLED_KB
Depends: libgtk-4-1, libadwaita-1-0, libgtksourceview-5-0, libspelling-1-2 | libspelling-1-1
Maintainer: Flash Contributors <noreply@flash.editor>
Description: Flash - Fast ephemeral text editor with 11 themes and Vim mode
 Flash is a minimalist Rust + GTK4 / Libadwaita text editor featuring the
 milky-white Flash Grenade theme, top 10 most-used developer themes,
 toggleable Vim modal editing, smart list formatting, and spellcheck.
EOF
  cat > "$DEB_ROOT/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true
gtk4-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true
update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
exit 0
EOF
  cat > "$DEB_ROOT/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true
gtk4-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true
update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
exit 0
EOF
  chmod 0755 "$DEB_ROOT/DEBIAN/postinst" "$DEB_ROOT/DEBIAN/postrm"
  DEB_OUT="$DIST_DIR/${APP_NAME}_${APP_VER}-${APP_REL}_${DEB_ARCH}.deb"
  dpkg-deb --build --root-owner-group "$DEB_ROOT" "$DEB_OUT"
  echo "    Created .deb: $DEB_OUT"
fi

if command -v rpmbuild >/dev/null 2>&1; then
  echo "==> 3. Building Fedora/RHEL/openSUSE .rpm package ($RPM_ARCH)..."
  RPM_TOP="$WORK_DIR/rpmbuild"
  mkdir -p "$RPM_TOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
  SPEC_FILE="$RPM_TOP/SPECS/${APP_NAME}.spec"
  cat > "$SPEC_FILE" <<EOF
Name:           $APP_NAME
Version:        $APP_VER
Release:        ${APP_REL}%{?dist}
Summary:        Flash - Fast ephemeral text editor with 11 themes and Vim mode
License:        GPL-3.0-or-later
Requires:       gtk4, libadwaita, gtksourceview5, libspelling
%global debug_package %{nil}

%description
Flash is a minimalist Rust + GTK4 / Libadwaita text editor featuring the
milky-white Flash Grenade theme, top 10 most-used developer themes,
toggleable Vim modal editing, smart list formatting, and spellcheck.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a "$STAGE_DIR/usr" %{buildroot}/usr

%post
glib-compile-schemas %{_datadir}/glib-2.0/schemas >/dev/null 2>&1 || :
gtk4-update-icon-cache -f -t %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
update-desktop-database -q %{_datadir}/applications >/dev/null 2>&1 || :

%postun
glib-compile-schemas %{_datadir}/glib-2.0/schemas >/dev/null 2>&1 || :
gtk4-update-icon-cache -f -t %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
update-desktop-database -q %{_datadir}/applications >/dev/null 2>&1 || :

%files
%{_bindir}/flash
%{_datadir}/applications/org.flash.Editor.desktop
%{_datadir}/metainfo/org.flash.Editor.metainfo.xml
%{_datadir}/glib-2.0/schemas/org.flash.Editor.gschema.xml
%{_datadir}/gtksourceview-5/styles/*.xml
%{_datadir}/icons/hicolor/*/apps/org.flash.Editor*
%{_datadir}/licenses/flash/LICENSE
EOF
  rpmbuild --define "_topdir $RPM_TOP" -bb "$SPEC_FILE"
  find "$RPM_TOP/RPMS" -name "*.rpm" -exec cp -f {} "$DIST_DIR/" \;
  echo "    Created .rpm in: $DIST_DIR"
fi

rm -rf "$WORK_DIR"
echo "==> Linux Packaging Complete! Output in: $DIST_DIR"
