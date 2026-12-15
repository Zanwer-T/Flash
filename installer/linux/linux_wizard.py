#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""
Flash v1.0.0 — Milky-White & Flashbang-Gold Graphical Setup Wizard & Uninstaller for Linux
Supports:
  - Graphical Tkinter Setup Wizard (with headless --silent & --build-packages CLI modes)
  - Per-user install (~/.local) without root or System-Wide Native Package (.deb / .rpm)
  - Automatic Rust/GTK4 dependency detection and installation helper
  - Dedicated flash-uninstall uninstaller
"""

import argparse
import os
import shutil
import subprocess
import sys
import threading
from pathlib import Path

APP_TITLE = "Flash"
APP_ID = "org.flash.Editor"
APP_VERSION = "1.0.0"


def check_missing_deps():
    missing = []
    env_path = os.path.expanduser("~/.cargo/bin") + ":" + os.environ.get("PATH", "")
    os.environ["PATH"] = env_path
    for cmd in ("cargo", "pkg-config", "blueprint-compiler", "glib-compile-resources", "glib-compile-schemas"):
        if not shutil.which(cmd):
            missing.append(cmd)
    if shutil.which("pkg-config"):
        for pc in ("gtk4", "libadwaita-1", "gtksourceview-5", "libspelling-1"):
            if subprocess.run(["pkg-config", "--exists", pc], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0:
                missing.append(pc)
    return missing


def install_user_local(src_root: Path, log_fn, prefix: Path):
    os.environ["PATH"] = os.path.expanduser("~/.cargo/bin") + ":" + os.environ.get("PATH", "")
    log_fn("==> Compiling Flash (Rust release)...")
    proc = subprocess.Popen(
        ["cargo", "build", "--release"],
        cwd=str(src_root),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    for line in proc.stdout:
        log_fn(line.rstrip())
    proc.wait()
    if proc.returncode != 0:
        raise RuntimeError(f"cargo build failed with exit code {proc.returncode}")

    bin_dir = prefix / "bin"
    apps_dir = prefix / "share" / "applications"
    schemas_dir = prefix / "share" / "glib-2.0" / "schemas"
    styles_dir = prefix / "share" / "gtksourceview-5" / "styles"
    icons_scal = prefix / "share" / "icons" / "hicolor" / "scalable" / "apps"
    icons_symb = prefix / "share" / "icons" / "hicolor" / "symbolic" / "apps"

    for d in (bin_dir, apps_dir, schemas_dir, styles_dir, icons_scal, icons_symb):
        d.mkdir(parents=True, exist_ok=True)

    log_fn(f"==> Installing files into {prefix} ...")
    shutil.copy2(src_root / "target" / "release" / "flash", bin_dir / "flash")
    os.chmod(bin_dir / "flash", 0o755)
    shutil.copy2(src_root / "data" / "org.flash.Editor.desktop", apps_dir / "org.flash.Editor.desktop")
    shutil.copy2(src_root / "data" / "org.flash.Editor.gschema.xml", schemas_dir / "org.flash.Editor.gschema.xml")
    for xml in (src_root / "data" / "gtksourceview-5" / "styles").glob("*.xml"):
        shutil.copy2(xml, styles_dir / xml.name)
    shutil.copy2(
        src_root / "data" / "icons" / "hicolor" / "scalable" / "apps" / "org.flash.Editor.svg",
        icons_scal / "org.flash.Editor.svg",
    )
    shutil.copy2(
        src_root / "data" / "icons" / "hicolor" / "symbolic" / "apps" / "org.flash.Editor-symbolic.svg",
        icons_symb / "org.flash.Editor-symbolic.svg",
    )

    subprocess.run(["glib-compile-schemas", str(schemas_dir)], check=False)
    if shutil.which("gtk4-update-icon-cache"):
        subprocess.run(["gtk4-update-icon-cache", "-f", "-t", str(prefix / "share" / "icons" / "hicolor")], check=False)
    if shutil.which("update-desktop-database"):
        subprocess.run(["update-desktop-database", "-q", str(apps_dir)], check=False)

    # Install flash-uninstall helper
    uninst = bin_dir / "flash-uninstall"
    uninst.write_text(
        f"""#!/usr/bin/env bash
set -euo pipefail
rm -f "{bin_dir}/flash" "{bin_dir}/flash-uninstall"
rm -f "{apps_dir}/org.flash.Editor.desktop"
rm -f "{schemas_dir}/org.flash.Editor.gschema.xml"
rm -f "{icons_scal}/org.flash.Editor.svg" "{icons_symb}/org.flash.Editor-symbolic.svg"
glib-compile-schemas "{schemas_dir}" >/dev/null 2>&1 || true
echo "Flash has been cleanly uninstalled from {prefix}."
""",
        encoding="utf-8",
    )
    os.chmod(uninst, 0o755)
    log_fn(f"==> Flash v{APP_VERSION} installed! Launch 'flash' or find Flash in your Applications menu.")


def run_build_packages(src_root: Path, caller_dir: Path, log_fn):
    script = src_root / "installer" / "linux" / "build-linux-packages.sh"
    os.chmod(script, 0o755)
    proc = subprocess.Popen(
        [str(script)],
        cwd=str(src_root),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    for line in proc.stdout:
        log_fn(line.rstrip())
    proc.wait()
    if proc.returncode != 0:
        raise RuntimeError(f"Package build failed with exit code {proc.returncode}")
    dist = src_root / "dist"
    for pkg in dist.glob("*"):
        shutil.copy2(pkg, caller_dir / pkg.name)
        log_fn(f"==> Copied package to {caller_dir / pkg.name}")


def run_gui(src_root: Path, caller_dir: Path):
    import tkinter as tk
    from tkinter import messagebox, scrolledtext, ttk

    root = tk.Tk()
    root.title(f"{APP_TITLE} v{APP_VERSION} — Linux Setup Wizard")
    root.geometry("760x540")
    root.configure(bg="#EAECEF")

    header = tk.Frame(root, bg="#DFE3E8", height=84)
    header.pack(fill="x")
    tk.Label(
        header,
        text=f"{APP_TITLE}  v{APP_VERSION}",
        font=("Sans", 20, "bold"),
        bg="#DFE3E8",
        fg="#272A30",
    ).pack(anchor="w", padx=24, pady=(14, 2))
    tk.Label(
        header,
        text="Grey & Milky-White Ephemeral Editor • Flash Grenade + Top 10 Themes • Toggleable Vim Mode",
        font=("Sans", 10),
        bg="#DFE3E8",
        fg="#5E6572",
    ).pack(anchor="w", padx=24, pady=(0, 12))

    body = tk.Frame(root, bg="#FAF9F6")
    body.pack(fill="both", expand=True, padx=24, pady=16)

    mode_var = tk.StringVar(value="user")
    tk.Radiobutton(
        body,
        text="Install for Current User (~/.local — no root password required)",
        variable=mode_var,
        value="user",
        bg="#FAF9F6",
        fg="#272A30",
        selectcolor="#DCE0E6",
        font=("Sans", 10, "bold"),
    ).pack(anchor="w", pady=4)
    tk.Radiobutton(
        body,
        text="Build Native System Packages (.deb / .rpm) into current directory",
        variable=mode_var,
        value="pkg",
        bg="#FAF9F6",
        fg="#272A30",
        selectcolor="#DCE0E6",
        font=("Sans", 10, "bold"),
    ).pack(anchor="w", pady=4)

    missing = check_missing_deps()
    if missing:
        tk.Label(
            body,
            text=f"Missing build tools/libraries: {', '.join(missing)}",
            bg="#E2E6EC",
            fg="#272A30",
            padx=10,
            pady=6,
        ).pack(fill="x", pady=(8, 8))

    log_box = scrolledtext.ScrolledText(body, height=16, bg="#FFFFFF", fg="#272A30", font=("Monospace", 9))
    log_box.pack(fill="both", expand=True, pady=(8, 12))

    def append_log(msg: str):
        root.after(0, lambda: (log_box.insert("end", msg + "\n"), log_box.see("end")))

    btn_frame = tk.Frame(body, bg="#FAF9F6")
    btn_frame.pack(fill="x")

    install_btn = tk.Button(
        btn_frame,
        text="Install Flash",
        bg="#525864",
        fg="#FFFFFF",
        activebackground="#3E444F",
        activeforeground="#FFFFFF",
        font=("Sans", 10, "bold"),
        padx=18,
        pady=8,
        relief="flat",
    )
    install_btn.pack(side="right")

    tk.Button(
        btn_frame,
        text="Close",
        bg="#DFE3E8",
        fg="#272A30",
        font=("Sans", 10),
        padx=14,
        pady=8,
        relief="flat",
        command=root.destroy,
    ).pack(side="right", padx=(0, 10))

    def worker():
        try:
            if mode_var.get() == "pkg":
                run_build_packages(src_root, caller_dir, append_log)
            else:
                install_user_local(src_root, append_log, Path.home() / ".local")
            root.after(0, lambda: messagebox.showinfo(APP_TITLE, f"{APP_TITLE} installation completed successfully!"))
        except Exception as exc:
            append_log(f"ERROR: {exc}")
            root.after(0, lambda: messagebox.showerror(APP_TITLE, str(exc)))
        finally:
            root.after(0, lambda: install_btn.config(state="normal"))

    def start_install():
        install_btn.config(state="disabled")
        threading.Thread(target=worker, daemon=True).start()

    install_btn.config(command=start_install)
    root.mainloop()


def main():
    parser = argparse.ArgumentParser(description=f"{APP_TITLE} Linux Setup Wizard")
    parser.add_argument("--src", required=True)
    parser.add_argument("--caller-dir", default=".")
    parser.add_argument("--silent", action="store_true")
    parser.add_argument("--build-packages", action="store_true")
    args = parser.parse_args()

    src_root = Path(args.src).resolve()
    caller_dir = Path(args.caller_dir).resolve()

    if args.build_packages:
        run_build_packages(src_root, caller_dir, print)
        return

    if args.silent or (not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY")):
        install_user_local(src_root, print, Path.home() / ".local")
        return

    try:
        run_gui(src_root, caller_dir)
    except Exception:
        install_user_local(src_root, print, Path.home() / ".local")


if __name__ == "__main__":
    main()
