#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

DIR="$(cd "$(dirname "$0")" && pwd)"
CONTENTS="$(cd "$DIR/.." && pwd)"
RES="$CONTENTS/Resources"
LIBS="$CONTENTS/libs"

export XDG_DATA_DIRS="$RES/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export GSETTINGS_SCHEMA_DIR="$RES/share/glib-2.0/schemas"
if [ -f "$LIBS/gdk-pixbuf-2.0/loaders.cache" ]; then
  export GDK_PIXBUF_MODULE_FILE="$LIBS/gdk-pixbuf-2.0/loaders.cache"
fi
if [ -d "$LIBS" ]; then
  export DYLD_FALLBACK_LIBRARY_PATH="$LIBS:${DYLD_FALLBACK_LIBRARY_PATH:-}"
fi

exec "$DIR/flash" "$@"
