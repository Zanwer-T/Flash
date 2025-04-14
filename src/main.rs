// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

mod application;
mod config;
mod emergency_saves;
mod list_formatter;
mod util;
mod window;

use gettextrs::{bind_textdomain_codeset, bindtextdomain, textdomain};
use gtk::{gio, glib, prelude::*};

use self::application::Application;
use config::{GETTEXT_PACKAGE, LOCALEDIR, PKGDATADIR};

fn main() -> glib::ExitCode {
    bindtextdomain(GETTEXT_PACKAGE, LOCALEDIR).expect("Unable to bind the text domain");
    bind_textdomain_codeset(GETTEXT_PACKAGE, "UTF-8")
        .expect("Unable to set the text domain encoding");
    textdomain(GETTEXT_PACKAGE).expect("Unable to switch to the text domain");

    let resources = gio::Resource::load(PKGDATADIR.to_owned() + "/buffer.gresource")
        .expect("Could not load resources");
    gio::resources_register(&resources);

    let app = Application::new();
    app.run()
}
