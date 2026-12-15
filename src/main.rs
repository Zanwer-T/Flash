// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-FileCopyrightText: 2026 Flash Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod config;
mod emergency_saves;
mod list_formatter;
mod themes;
mod util;
mod win32;
mod window;

use gettextrs::{bind_textdomain_codeset, bindtextdomain, textdomain};
use gtk::{gio, glib, prelude::*};

use self::application::Application;
use config::GETTEXT_PACKAGE;

const GRESOURCE_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/flash.gresource"));

fn resolve_locale_dir() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe.parent().and_then(|p| p.parent()) {
            let candidate = root.join("share").join("locale");
            if candidate.is_dir() {
                return candidate;
            }
        }
    }
    std::path::PathBuf::from(config::LOCALEDIR)
}

fn main() -> glib::ExitCode {
    win32::init_early_win32();

    let locale_dir = resolve_locale_dir();
    let _ = bindtextdomain(GETTEXT_PACKAGE, locale_dir);
    let _ = bind_textdomain_codeset(GETTEXT_PACKAGE, "UTF-8");
    let _ = textdomain(GETTEXT_PACKAGE);

    let resources = gio::Resource::from_data(&glib::Bytes::from_static(GRESOURCE_BYTES))
        .expect("Could not load embedded Flash resources");
    gio::resources_register(&resources);

    glib::set_application_name(config::APP_NAME);

    let app = Application::new();
    app.run()
}
