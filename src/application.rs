// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-FileCopyrightText: 2026 Flash Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::{prelude::*, subclass::prelude::*};
use glib::{clone, OptionArg, OptionFlags};
use gtk::{gdk, gio, glib};
use log::LevelFilter;
use std::env;
use std::ops::ControlFlow;

use crate::{config, emergency_saves, themes, util::i18n::i18n, window::Window};

mod imp {
    use super::*;
    use std::cell::{Cell, OnceCell, RefCell};

    #[derive(Debug)]
    pub struct Application {
        pub settings: gio::Settings,
        pub windows: RefCell<Vec<Window>>,
        pub paste_into_next_window: Cell<bool>,
        pub debug_session: Cell<bool>,
        pub theme_css_provider: OnceCell<gtk::CssProvider>,
    }

    impl Default for Application {
        fn default() -> Self {
            Self {
                settings: gio::Settings::new(config::APP_ID),
                windows: RefCell::new(Vec::new()),
                paste_into_next_window: Cell::new(false),
                debug_session: Cell::new(false),
                theme_css_provider: OnceCell::new(),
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
            themes::ensure_style_schemes_registered();
            let css_provider = self.theme_css_provider.get_or_init(gtk::CssProvider::new);
            if let Some(display) = gdk::Display::default() {
                gtk::style_context_add_provider_for_display(
                    &display,
                    css_provider,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }
            widget.setup_settings();
            widget.setup_gactions();
            widget.apply_style();

            log::debug!("Flash v{}", config::VERSION);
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
            .property("resource-base-path", "/org/flash/Editor")
            .build();

        app.add_main_option(
            "new",
            b'n'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            &i18n("Create a new Flash window"),
            None,
        );

        app.add_main_option(
            "new-from-clipboard",
            b'c'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            &i18n("Create a Flash window with the contents of the clipboard"),
            None,
        );

        app.add_main_option(
            "debug-session",
            b'd'.into(),
            OptionFlags::NONE,
            OptionArg::None,
            &i18n("Enable debug logging (overwritten by RUST_LOG)"),
            None,
        );

        app.connect_handle_local_options(|app, options| {
            if options.contains("new") {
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

    pub fn settings(&self) -> gio::Settings {
        self.imp().settings.clone()
    }

    /// Resolve the active FlashTheme (taking `style-variant == "follow"` into account)
    pub fn active_theme(&self) -> &'static themes::FlashTheme {
        let imp = self.imp();
        let style_variant = imp.settings.string("style-variant");
        let theme_id = imp.settings.string("color-theme");
        let style_mgr = adw::StyleManager::default();
        let chosen = themes::by_id(theme_id.as_str());

        if style_variant == "follow" {
            if style_mgr.is_dark() && !chosen.is_dark {
                themes::by_id("one-dark-pro")
            } else if !style_mgr.is_dark() && chosen.is_dark {
                themes::by_id("flash-grenade")
            } else {
                chosen
            }
        } else {
            chosen
        }
    }

    /// Apply active Flash color theme (Flash Grenade or Top 10) across Libadwaita + all windows
    pub fn apply_style(&self) {
        let imp = self.imp();
        let style_variant = imp.settings.string("style-variant");
        let style_mgr = adw::StyleManager::default();

        if style_variant == "follow" {
            style_mgr.set_color_scheme(adw::ColorScheme::Default);
        } else {
            let chosen = themes::by_id(imp.settings.string("color-theme").as_str());
            let scheme = if chosen.is_dark {
                adw::ColorScheme::ForceDark
            } else {
                adw::ColorScheme::ForceLight
            };
            style_mgr.set_color_scheme(scheme);
        }

        let effective_theme = self.active_theme();
        let css = themes::build_css(effective_theme);
        if let Some(provider) = imp.theme_css_provider.get() {
            provider.load_from_string(&css);
        }
        self.style_windows();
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
            builder.filter(Some("flash"), level);
            builder.init();
        }
    }

    fn setup_settings(&self) {
        adw::StyleManager::default().connect_dark_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                if this.imp().settings.string("style-variant") == "follow" {
                    this.apply_style();
                } else {
                    this.style_windows();
                }
            }
        ));
        adw::StyleManager::default().connect_high_contrast_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| this.style_windows()
        ));
        self.imp().settings.connect_changed(
            Some("color-theme"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_, _| this.apply_style()
            ),
        );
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
        let select_theme_action = gio::ActionEntry::builder("select-theme")
            .parameter_type(Some(glib::VariantTy::STRING))
            .activate(move |app: &Self, _, param| {
                if let Some(theme_id) = param.and_then(|v| v.get::<String>()) {
                    let theme = themes::by_id(&theme_id);
                    let settings = &app.imp().settings;
                    let variant = if theme.is_dark { "dark" } else { "light" };
                    let _ = settings.set_string("style-variant", variant);
                    let _ = settings.set_string("color-theme", theme.id);
                    app.apply_style();
                }
            })
            .build();
        self.add_action_entries([
            create_action,
            create_from_clipboard_action,
            quit_action,
            about_action,
            window_moving_help_action,
            select_theme_action,
        ]);

        self.set_accels_for_action("app.create-window", &["<ctrl>n"]);
        self.set_accels_for_action("app.create-window-from-clipboard", &["<ctrl><shift>v"]);
        self.set_accels_for_action("app.quit", &["<ctrl>q"]);

        self.set_accels_for_action("win.show-preferences", &["<ctrl>comma"]);
        self.set_accels_for_action("win.toggle-vim-mode", &["<ctrl><alt>v"]);
        self.set_accels_for_action("win.close", &["<ctrl>w"]);
        self.set_accels_for_action("win.toggle-fullscreen", &["F11"]);
        self.set_accels_for_action(
            "win.increase-font-size",
            &["<ctrl>plus", "<ctrl>equal", "<ctrl>KP_Add"],
        );
        self.set_accels_for_action(
            "win.decrease-font-size",
            &["<ctrl>minus", "<ctrl>underscore", "<ctrl>KP_Subtract"],
        );
        self.set_accels_for_action("win.reset-font-size", &["<ctrl>0", "<ctrl>KP_0"]);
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
            .application_name("Flash")
            .application_icon(config::APP_ID)
            .developer_name("Flash Contributors (based on GNOME Buffer by Chris Heywood)")
            .version(config::VERSION)
            .comments("Minimal ephemeral text editor featuring the Flash Grenade theme, top 10 editor themes, and toggleable Vim mode.")
            .copyright("© 2024-2026 Flash & GNOME Buffer Contributors")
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

        let text = i18n(
            "Flash is designed for fast, distraction-free keyboard workflows.\n\n\
Drag anywhere along the top bar to move the window, or double-click the top bar to maximize/restore.\n\
Toggle Vim mode anytime with Ctrl+Alt+V, open Preferences with Ctrl+,, or search with Ctrl+F.",
        );

        if let Some(window) = self.imp().windows.borrow().last() {
            window.set_text(text);
        }
    }
}
