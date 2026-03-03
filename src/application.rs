// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::{prelude::*, subclass::prelude::*};
use glib::{clone, OptionArg, OptionFlags};
use gtk::{gio, glib};
use log::LevelFilter;
use std::env;
use std::ops::ControlFlow;

use crate::{config, emergency_saves, util::i18n::i18n, window::Window};

mod imp {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Debug)]
    pub struct Application {
        pub settings: gio::Settings,
        pub windows: RefCell<Vec<Window>>,
        pub paste_into_next_window: Cell<bool>,
        pub debug_session: Cell<bool>,
    }

    impl Default for Application {
        fn default() -> Self {
            Self {
                settings: gio::Settings::new(config::APP_ID),
                windows: RefCell::new(Vec::new()),
                paste_into_next_window: Cell::new(false),
                debug_session: Cell::new(false),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Application {
        const NAME: &'static str = "Application";
        type Type = super::Application;
        type ParentType = adw::Application;
    }

    impl ApplicationImpl for Application {
        fn startup(&self) {
            self.parent_startup();
            let widget = self.obj();
            widget.init_logging();
            widget.setup_settings();
            widget.setup_gactions();

            log::debug!("Buffer v{}", config::VERSION);
        }

        fn activate(&self) {
            let window = self.obj().create_window();
            if self.paste_into_next_window.get() {
                window.set_to_paste_during_init();
                self.paste_into_next_window.replace(false);
            }
        }
    }

    impl ObjectImpl for Application {}
    impl GtkApplicationImpl for Application {}
    impl AdwApplicationImpl for Application {}
}

impl Default for Application {
    fn default() -> Self {
        gio::Application::default()
            .and_downcast::<Application>()
            .unwrap()
    }
}

glib::wrapper! {
    pub struct Application(ObjectSubclass<imp::Application>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl Application {
    pub fn new() -> Self {
        let app: Self = glib::Object::builder()
            .property("application-id", config::APP_ID)
            .property("flags", gio::ApplicationFlags::empty())
            .property("resource-base-path", "/org/gnome/gitlab/cheywood/Buffer")
            .build();

        app.add_main_option(
            "new",
            b'n'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            // Translators: Description, CLI option
            &i18n("Create a buffer"),
            None,
        );

        app.add_main_option(
            "new-from-clipboard",
            b'c'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            // Translators: Description, CLI option
            &i18n("Create a buffer with the contents of the clipboard"),
            None,
        );

        app.add_main_option(
            "debug-session",
            b'd'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            // Translators: Description, CLI option
            &i18n("Enable debug logging (overwritten by RUST_LOG)"),
            None,
        );

        app.connect_handle_local_options(|app, options| {
            if options.contains("new") {
                // Application needs to be registered to send action if remote instance
                if app.register(gio::Cancellable::NONE).is_err() {
                    log::error!("Failed to register app for CLI option");
                    return ControlFlow::Break(glib::ExitCode::FAILURE);
                }
                if app.is_remote() {
                    app.activate_action("create-window", None);
                    return ControlFlow::Break(glib::ExitCode::SUCCESS);
                }
            }

            if options.contains("new-from-clipboard") {
                // Application needs to be registered to send action if remote instance
                if app.register(gio::Cancellable::NONE).is_err() {
                    log::error!("Failed to register app for CLI option");
                    return ControlFlow::Break(glib::ExitCode::FAILURE);
                }
                if app.is_remote() {
                    app.activate_action("create-window-from-clipboard", None);
                    return ControlFlow::Break(glib::ExitCode::SUCCESS);
                } else {
                    app.imp().paste_into_next_window.replace(true);
                }
            }
            app.imp()
                .debug_session
                .replace(options.contains("debug-session"));
            ControlFlow::Continue(())
        });

        app
    }

    /// Fetch the `gio::Settings` object
    pub fn settings(&self) -> gio::Settings {
        self.imp().settings.clone()
    }

    /// Apply the colour scheme on libadwaita style manager's based on configuration
    pub fn apply_style(&self) {
        let imp = self.imp();
        let style = imp.settings.string("style-variant");
        let scheme = if style == "dark" {
            adw::ColorScheme::ForceDark
        } else if style == "light" {
            adw::ColorScheme::ForceLight
        } else {
            adw::ColorScheme::Default
        };
        adw::StyleManager::default().set_color_scheme(scheme);
    }

    fn init_logging(&self) {
        let mut builder = pretty_env_logger::formatted_timed_builder();
        if let Ok(val) = env::var("RUST_LOG") {
            builder.parse_default_env();
            builder.init();
            log::debug!("Configuring logging from env var RUST_LOG ('{val}')");
        } else {
            let level = if self.imp().debug_session.get() || config::is_development_build() {
                LevelFilter::Debug
            } else {
                LevelFilter::Info
            };
            builder.filter(Some("buffer"), level);
            builder.init();
        }
    }

    fn setup_settings(&self) {
        adw::StyleManager::default().connect_dark_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| this.style_windows()
        ));
        adw::StyleManager::default().connect_high_contrast_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| this.style_windows()
        ));
    }

    fn setup_gactions(&self) {
        let create_action = gio::ActionEntry::builder("create-window")
            .activate(move |app: &Self, _, _| {
                app.create_window();
            })
            .build();
        let create_from_clipboard_action =
            gio::ActionEntry::builder("create-window-from-clipboard")
                .activate(move |app: &Self, _, _| {
                    let window = app.create_window();
                    window.set_to_paste_during_init();
                })
                .build();
        let window_moving_help_action = gio::ActionEntry::builder("window-moving-help")
            .activate(move |app: &Self, _, _| {
                app.show_window_moving_help();
            })
            .build();
        let quit_action = gio::ActionEntry::builder("quit")
            .activate(move |app: &Self, _, _| app.quit_or_close_window())
            .build();
        let about_action = gio::ActionEntry::builder("about")
            .activate(move |app: &Self, _, _| app.show_about())
            .build();
        self.add_action_entries([
            create_action,
            create_from_clipboard_action,
            quit_action,
            about_action,
            window_moving_help_action,
        ]);

        self.set_accels_for_action("app.create-window", &["<ctrl>n"]);
        self.set_accels_for_action("app.create-window-from-clipboard", &["<ctrl><shift>v"]);
        self.set_accels_for_action("app.quit", &["<ctrl>q"]);

        self.set_accels_for_action("win.show-preferences", &["<ctrl>comma"]);
        self.set_accels_for_action("win.close", &["<ctrl>w"]);
        self.set_accels_for_action("win.toggle-fullscreen", &["F11"]);
        self.set_accels_for_action("win.increase-font-size", &["<ctrl>plus", "<ctrl>equal"]);
        self.set_accels_for_action(
            "win.decrease-font-size",
            &["<ctrl>minus", "<ctrl>underscore"],
        );
        self.set_accels_for_action("win.reset-font-size", &["<ctrl>0"]);
        self.set_accels_for_action("win.increase-line-length", &["<ctrl>Up"]);
        self.set_accels_for_action("win.decrease-line-length", &["<ctrl>Down"]);
        self.set_accels_for_action("win.toggle-line-length-limit", &["<shift><ctrl>l"]);
        self.set_accels_for_action("win.enter-search", &["<ctrl>f"]);
        self.set_accels_for_action("win.go-back-or-cancel", &["Escape"]);
        self.set_accels_for_action("win.menu", &["F10"]);

        self.set_accels_for_action("editor-search.forward", &["<ctrl>g"]);
        self.set_accels_for_action("editor-search.backward", &["<shift><ctrl>g"]);
        self.set_accels_for_action("editor-search.toggle-replace", &["<ctrl>h"]);
    }

    fn create_window(&self) -> Window {
        let imp = self.imp();

        let window = Window::new(self);
        self.add_window(&window);
        window.present();

        window.connect_close_request(clone!(
            #[weak(rename_to = this)]
            self,
            #[upgrade_or_panic]
            move |window| {
                this.on_close_request(window);
                glib::Propagation::Proceed
            }
        ));
        imp.windows.borrow_mut().push(window.clone());
        window
    }

    fn on_close_request(&self, window: &Window) {
        let recovery_files = self.imp().settings.int("emergency-recovery-files");
        if recovery_files > 0 {
            let text = window.text();
            if text.trim() != "" {
                emergency_saves::save(recovery_files, text);
            }
        }
        let mut windows = self.imp().windows.borrow_mut();
        if let Some(index) = windows.iter().position(|value| *value == *window) {
            windows.remove(index);
        }
    }

    fn show_about(&self) {
        let window = self.active_window().unwrap();
        let about = adw::AboutDialog::builder()
            .application_name("Buffer")
            .application_icon(config::APP_ID)
            .developer_name("Chris Heywood")
            .version(config::VERSION)
            // Translators: Replace "translator-credits" with your names, one name per line (ie.
            // separate multiple translators with "\n")
            .translator_credits(i18n("translator-credits"))
            .copyright("© 2024-2025 Chris Heywood")
            .issue_url("https://gitlab.gnome.org/cheywood/buffer/-/issues")
            .website("https://gitlab.gnome.org/cheywood/buffer/")
            .license_type(gtk::License::Gpl30)
            .build();

        about.present(Some(&window));
    }

    fn style_windows(&self) {
        for window in self.imp().windows.borrow_mut().iter() {
            window.apply_style();
        }
    }

    fn quit_or_close_window(&self) {
        let imp = self.imp();
        if imp.settings.boolean("quit-closes-window") {
            if let Some(window) = self.active_window() {
                window.close();
            }
        } else {
            for window in imp.windows.borrow_mut().drain(..) {
                window.close();
            }
        }
    }

    fn show_window_moving_help(&self) {
        self.create_window();

        // Translators: Help
        let text = i18n(
            "Buffer is designed for keyboard workflows on the desktop.\n\n\
One of the easiest ways to move windows under most Linux desktop environments is by \
holding the super key and dragging the window. The super key is typically found \
between ctrl and alt with a Microsoft Windows logo on it.\n\n\
While less convenient it's also possible to move the window by dragging from the \
area around the menu button.",
        );

        if let Some(window) = self.imp().windows.borrow().last() {
            window.set_text(text);
        }
    }
}
