#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Generates all Flash raster PNG, Windows multi-resolution .ico, and macOS Retina .icns assets
# from data/icons/hicolor/scalable/apps/org.flash.Editor.svg.

import os
import shutil
import struct
import subprocess
import tempfile

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SVG_PATH = os.path.join(
    REPO_ROOT, "data", "icons", "hicolor", "scalable", "apps", "org.flash.Editor.svg"
)
PIXMAPS_DIR = os.path.join(REPO_ROOT, "pixmaps")
WIN32_DIR = os.path.join(REPO_ROOT, "build-aux", "win32")
INSTALLER_DIR = os.path.join(REPO_ROOT, "installer")

RSVG_CANDIDATES = [
    shutil.which("rsvg-convert"),
    os.path.join(os.environ.get("MSYS2_ROOT", ""), "ucrt64", "bin", "rsvg-convert.exe")
    if os.environ.get("MSYS2_ROOT")
    else None,
    r"C:\msys64\ucrt64\bin\rsvg-convert.exe",
    r"C:\msys64\mingw64\bin\rsvg-convert.exe",
]


def find_rsvg():
    for cand in RSVG_CANDIDATES:
        if cand and os.path.isfile(cand):
            return cand
    raise FileNotFoundError("rsvg-convert not found in PATH or MSYS2")


def render_png(rsvg_exe, size, out_path):
    subprocess.run(
        [rsvg_exe, "-w", str(size), "-h", str(size), SVG_PATH, "-o", out_path],
        check=True,
    )


def write_ico(png_map, out_path):
    sizes = sorted(png_map.keys())
    count = len(sizes)
    header = struct.pack("<HHH", 0, 1, count)
    entries = bytearray()
    payload = bytearray()
    offset = 6 + 16 * count
    for sz in sizes:
        data = png_map[sz]
        w_byte = 0 if sz >= 256 else sz
        h_byte = 0 if sz >= 256 else sz
        entries += struct.pack("<BBBBHHII", w_byte, h_byte, 0, 0, 1, 32, len(data), offset)
        payload += data
        offset += len(data)
    with open(out_path, "wb") as f:
        f.write(header)
        f.write(entries)
        f.write(payload)


def write_icns(png_map, out_path):
    chunks = [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic10", 1024),
    ]
    body = bytearray()
    for tag, sz in chunks:
        if sz in png_map:
            data = png_map[sz]
            body += tag + struct.pack(">I", 8 + len(data)) + data
    total_len = 8 + len(body)
    with open(out_path, "wb") as f:
        f.write(b"icns" + struct.pack(">I", total_len) + body)


def main():
    rsvg = find_rsvg()
    png_map = {}
    with tempfile.TemporaryDirectory() as tmp:
        for sz in (16, 24, 32, 48, 64, 128, 256, 512, 1024):
            p = os.path.join(tmp, f"icon_{sz}.png")
            render_png(rsvg, sz, p)
            with open(p, "rb") as f:
                png_map[sz] = f.read()

    os.makedirs(PIXMAPS_DIR, exist_ok=True)
    os.makedirs(WIN32_DIR, exist_ok=True)
    os.makedirs(INSTALLER_DIR, exist_ok=True)

    shutil.copyfile(SVG_PATH, os.path.join(PIXMAPS_DIR, "flash.svg"))
    with open(os.path.join(PIXMAPS_DIR, "flash.png"), "wb") as f:
        f.write(png_map[512])
    with open(os.path.join(INSTALLER_DIR, "flash.png"), "wb") as f:
        f.write(png_map[256])

    ico_path = os.path.join(WIN32_DIR, "org.flash.Editor.ico")
    write_ico({sz: png_map[sz] for sz in (16, 24, 32, 48, 64, 128, 256)}, ico_path)
    shutil.copyfile(ico_path, os.path.join(PIXMAPS_DIR, "flash.ico"))

    icns_path = os.path.join(PIXMAPS_DIR, "flash.icns")
    write_icns(png_map, icns_path)

    # Also copy scalable SVG to Devel variant so meson/dev profiles stay consistent
    devel_svg = os.path.join(
        REPO_ROOT, "data", "icons", "hicolor", "scalable", "apps", "org.flash.Editor.Devel.svg"
    )
    shutil.copyfile(SVG_PATH, devel_svg)

    print("Generated Flash SVG, PNG (256/512), ICO (16..256), and ICNS (16..1024) cleanly.")


if __name__ == "__main__":
    main()
