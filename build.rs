use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn blueprint_command() -> Command {
    if cfg!(windows) {
        let ucrt_blp = Path::new(r"C:\msys64\ucrt64\bin\blueprint-compiler");
        if ucrt_blp.is_file() {
            let mut c = Command::new("python3");
            c.arg(ucrt_blp);
            return c;
        }
    }
    Command::new("blueprint-compiler")
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let data_dir = manifest_dir.join("data");
    let ui_dir = data_dir.join("ui");

    let blp_files = [
        "editor_search_entry.blp",
        "editor_search_header_bar.blp",
        "editor_text_view.blp",
        "font_size_selector.blp",
        "preferences_dialog.blp",
        "theme_selector.blp",
        "timed_revealer_notification.blp",
        "window.blp",
    ];

    let blp_out_dir = out_dir.join("blp");
    fs::create_dir_all(&blp_out_dir).expect("Failed to create blp output dir");

    let mut cmd = blueprint_command();
    cmd.arg("batch-compile")
        .arg("--minify")
        .arg(&blp_out_dir)
        .arg(&data_dir);

    for f in &blp_files {
        let full = ui_dir.join(f);
        println!("cargo:rerun-if-changed={}", full.display());
        cmd.arg(full);
    }

    let status = cmd.status().expect("Failed to execute blueprint-compiler");
    assert!(status.success(), "blueprint-compiler failed");

    // Compile GTK GResource bundle
    let gresource_xml = data_dir.join("flash.gresource.xml");
    let gresource_out = out_dir.join("flash.gresource");
    println!("cargo:rerun-if-changed={}", gresource_xml.display());
    println!("cargo:rerun-if-changed={}", ui_dir.join("style.css").display());

    let status = Command::new("glib-compile-resources")
        .arg("--sourcedir")
        .arg(&blp_out_dir)
        .arg("--sourcedir")
        .arg(&data_dir)
        .arg("--target")
        .arg(&gresource_out)
        .arg(&gresource_xml)
        .status()
        .expect("Failed to execute glib-compile-resources");
    assert!(status.success(), "glib-compile-resources failed");

    // Embed Windows multi-resolution PE icon & version resource
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        let ico_path = manifest_dir
            .join("build-aux")
            .join("win32")
            .join("org.flash.Editor.ico");
        println!("cargo:rerun-if-changed={}", ico_path.display());

        let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");
        let rc_filled = format!(
            r#"#include <winver.h>

1 ICON "{ico_escaped}"

VS_VERSION_INFO VERSIONINFO
  FILEVERSION 1,0,0,0
  PRODUCTVERSION 1,0,0,0
  FILEFLAGSMASK 0
  FILEFLAGS 0
  FILEOS VOS__WINDOWS32
  FILETYPE VFT_APP
  FILESUBTYPE VFT2_UNKNOWN
  BEGIN
    BLOCK "StringFileInfo"
    BEGIN
      BLOCK "040904B0"
      BEGIN
        VALUE "CompanyName", "Flash"
        VALUE "FileDescription", "Flash - Ephemeral Text Editor"
        VALUE "FileVersion", "1.0.0"
        VALUE "InternalName", "flash"
        VALUE "LegalCopyright", "Copyright 2024-2026 Flash & GNOME Buffer Contributors (GPL-3.0-or-later)"
        VALUE "OriginalFilename", "flash.exe"
        VALUE "ProductName", "Flash"
        VALUE "ProductVersion", "1.0.0"
      END
    END
    BLOCK "VarFileInfo"
    BEGIN
      VALUE "Translation", 0x409, 1200
    END
  END
"#
        );

        let rc_path = out_dir.join("win32.rc");
        let res_obj = out_dir.join("win32_res.o");
        fs::write(&rc_path, rc_filled).expect("Failed to write win32.rc");

        let status = Command::new("windres")
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res_obj)
            .status()
            .expect("Failed to execute windres");
        assert!(status.success(), "windres failed");

        println!("cargo:rustc-link-arg={}", res_obj.display());
        println!("cargo:rustc-link-lib=dylib=user32");
        println!("cargo:rustc-link-lib=dylib=kernel32");
        println!("cargo:rustc-link-lib=dylib=shell32");
        println!("cargo:rustc-link-lib=dylib=ole32");
    }
}
