#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""
Flash v1.0.0 — Milky-White & Flashbang-Gold Graphical Setup Wizard for macOS
Supports Apple Silicon (arm64) & Intel (x86_64):
  - Installs standalone Flash.app into /Applications or ~/Applications
  - Optional export of native macOS .pkg Graphical Setup Wizard & .dmg Disk Image
  - Creates Uninstall Flash.command
"""

import argparse
import os
import shutil
import subprocess
import threading
from pathlib import Path

APP_TITLE = "Flash"
APP_VERSION = "1.0.0"


def setup_env():
    prefix = "/opt/homebrew" if Path("/opt/homebrew").is_dir() else "/usr/local"
    extra = [os.path.expanduser("~/.cargo/bin"), f"{prefix}/bin", f"{prefix}/opt/gettext/bin"]
    os.environ["PATH"] = ":".join(extra) + ":" + os.environ.get("PATH", "")
    os.environ["PKG_CONFIG_PATH"] = f"{prefix}/lib/pkgconfig:{prefix}/share/pkgconfig:" + os.environ.get("PKG_CONFIG_PATH", "")
    os.environ["GETTEXT_DIR"] = f"{prefix}/opt/gettext"
    return prefix


def build_and_install_app(src_root: Path, dest_apps_dir: Path, log_fn):
    prefix = setup_env()
    log_fn("==> Compiling Flash (Rust release) for macOS...")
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

    dest_apps_dir.mkdir(parents=True, exist_ok=True)
    app_bundle = dest_apps_dir / "Flash.app"
    if app_bundle.exists():
        shutil.rmtree(app_bundle)

    contents = app_bundle / "Contents"
    macos_bin = contents / "MacOS"
    res_dir = contents / "Resources"
    libs_dir = contents / "libs"
    for d in (
        macos_bin,
        res_dir / "share" / "glib-2.0" / "schemas",
        res_dir / "share" / "gtksourceview-5" / "styles",
        res_dir / "share" / "icons" / "hicolor" / "scalable" / "apps",
        libs_dir,
    ):
        d.mkdir(parents=True, exist_ok=True)

    shutil.copy2(src_root / "target" / "release" / "flash", macos_bin / "flash")
    shutil.copy2(src_root / "macos" / "flash.sh", macos_bin / "flash.sh")
    os.chmod(macos_bin / "flash", 0o755)
    os.chmod(macos_bin / "flash.sh", 0o755)

    plist_in = (src_root / "macos" / "Info.plist.in").read_text(encoding="utf-8")
    (contents / "Info.plist").write_text(plist_in.replace("@VERSION@", APP_VERSION), encoding="utf-8")
    shutil.copy2(src_root / "pixmaps" / "flash.icns", res_dir / "flash.icns")
    for xml in (src_root / "data" / "gtksourceview-5" / "styles").glob("*.xml"):
        shutil.copy2(xml, res_dir / "share" / "gtksourceview-5" / "styles" / xml.name)
    shutil.copy2(
        src_root / "data" / "icons" / "hicolor" / "scalable" / "apps" / "org.flash.Editor.svg",
        res_dir / "share" / "icons" / "hicolor" / "scalable" / "apps" / "org.flash.Editor.svg",
    )

    brew_schemas = Path(prefix) / "share" / "glib-2.0" / "schemas"
    if brew_schemas.is_dir():
        for xml in brew_schemas.glob("org.gtk.gtk4.*.xml"):
            shutil.copy2(xml, res_dir / "share" / "glib-2.0" / "schemas" / xml.name)
    shutil.copy2(src_root / "data" / "org.flash.Editor.gschema.xml", res_dir / "share" / "glib-2.0" / "schemas" / "org.flash.Editor.gschema.xml")
    subprocess.run(["glib-compile-schemas", str(res_dir / "share" / "glib-2.0" / "schemas")], check=False)

    if shutil.which("dylibbundler"):
        log_fn("==> Bundling GTK4/Libadwaita dylibs...")
        subprocess.run(
            ["dylibbundler", "-od", "-b", "-x", str(macos_bin / "flash"), "-d", str(libs_dir), "-p", "@executable_path/../libs/"],
            check=False,
        )

    subprocess.run(["codesign", "--force", "--deep", "--sign", "-", str(app_bundle)], check=False)

    uninst = dest_apps_dir / "Uninstall Flash.command"
    uninst.write_text(
        f"""#!/usr/bin/env bash
set -euo pipefail
rm -rf "{app_bundle}"
echo "Flash.app has been removed."
""",
        encoding="utf-8",
    )
    os.chmod(uninst, 0o755)
    log_fn(f"==> Installed {app_bundle} successfully!")


def run_build_pkg_dmg(src_root: Path, caller_dir: Path, log_fn):
    script = src_root / "installer" / "macos" / "build-macos-packages.sh"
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
        raise RuntimeError(f"macOS package build failed with exit code {proc.returncode}")
    for pkg in (src_root / "dist").glob("*"):
        shutil.copy2(pkg, caller_dir / pkg.name)
        log_fn(f"==> Exported {caller_dir / pkg.name}")


def run_gui(src_root: Path, caller_dir: Path):
    import tkinter as tk
    from tkinter import messagebox, scrolledtext

    root = tk.Tk()
    root.title(f"{APP_TITLE} v{APP_VERSION} — macOS Setup Wizard")
    root.geometry("760x540")
    root.configure(bg="#EAECEF")

    header = tk.Frame(root, bg="#DFE3E8", height=84)
    header.pack(fill="x")
    tk.Label(header, text=f"{APP_TITLE}  v{APP_VERSION}", font=("Helvetica", 20, "bold"), bg="#DFE3E8", fg="#272A30").pack(anchor="w", padx=24, pady=(14, 2))
    tk.Label(header, text="Grey & Milky-White Ephemeral Editor • Flash Grenade + Top 10 Themes • Vim Mode", font=("Helvetica", 11), bg="#DFE3E8", fg="#5E6572").pack(anchor="w", padx=24, pady=(0, 12))

    body = tk.Frame(root, bg="#FAF9F6")
    body.pack(fill="both", expand=True, padx=24, pady=16)

    mode_var = tk.StringVar(value="user")
    tk.Radiobutton(body, text="Install Flash.app to ~/Applications (Current User)", variable=mode_var, value="user", bg="#FAF9F6", fg="#272A30", font=("Helvetica", 11, "bold")).pack(anchor="w", pady=4)
    tk.Radiobutton(body, text="Install Flash.app to /Applications (All Users)", variable=mode_var, value="system", bg="#FAF9F6", fg="#272A30", font=("Helvetica", 11, "bold")).pack(anchor="w", pady=4)
    tk.Radiobutton(body, text="Build Native .pkg Setup Wizard & .dmg Disk Image", variable=mode_var, value="pkgdmg", bg="#FAF9F6", fg="#272A30", font=("Helvetica", 11, "bold")).pack(anchor="w", pady=4)

    log_box = scrolledtext.ScrolledText(body, height=15, bg="#FFFFFF", fg="#272A30", font=("Menlo", 10))
    log_box.pack(fill="both", expand=True, pady=(10, 12))

    def append_log(msg: str):
        root.after(0, lambda: (log_box.insert("end", msg + "\n"), log_box.see("end")))

    btn_frame = tk.Frame(body, bg="#FAF9F6")
    btn_frame.pack(fill="x")
    install_btn = tk.Button(btn_frame, text="Install Flash", bg="#525864", fg="#FFFFFF", activebackground="#3E444F", activeforeground="#FFFFFF", font=("Helvetica", 11, "bold"), padx=18, pady=8, relief="flat")
    install_btn.pack(side="right")

    def worker():
        try:
            m = mode_var.get()
            if m == "pkgdmg":
                run_build_pkg_dmg(src_root, caller_dir, append_log)
            elif m == "system":
                build_and_install_app(src_root, Path("/Applications"), append_log)
            else:
                build_and_install_app(src_root, Path.home() / "Applications", append_log)
            root.after(0, lambda: messagebox.showinfo(APP_TITLE, "Flash installation completed!"))
        except Exception as exc:
            append_log(f"ERROR: {exc}")
            root.after(0, lambda: messagebox.showerror(APP_TITLE, str(exc)))
        finally:
            root.after(0, lambda: install_btn.config(state="normal"))

    install_btn.config(command=lambda: (install_btn.config(state="disabled"), threading.Thread(target=worker, daemon=True).start()))
    root.mainloop()


def main():
    parser = argparse.ArgumentParser(description=f"{APP_TITLE} macOS Setup Wizard")
    parser.add_argument("--src", required=True)
    parser.add_argument("--caller-dir", default=".")
    parser.add_argument("--silent", action="store_true")
    parser.add_argument("--build-pkg-dmg", action="store_true")
    args = parser.parse_args()

    src_root = Path(args.src).resolve()
    caller_dir = Path(args.caller_dir).resolve()

    if args.build_pkg_dmg:
        run_build_pkg_dmg(src_root, caller_dir, print)
        return

    if args.silent:
        build_and_install_app(src_root, Path.home() / "Applications", print)
        return

    try:
        run_gui(src_root, caller_dir)
    except Exception:
        build_and_install_app(src_root, Path.home() / "Applications", print)


if __name__ == "__main__":
    main()
