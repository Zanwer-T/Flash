// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-FileCopyrightText: 2026 Flash Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

mod editor_search_header_bar;
mod editor_text_view;
mod font_size_selector;
mod preferences_dialog;
mod theme_selector;
mod timed_revealer_notification;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gio::prelude::SettingsExtManual;
use gio::{SimpleAction, SimpleActionGroup};
use glib::clone;
use gtk::{gdk, gio, glib, prelude::WidgetExt};
use sourceview::prelude::*;
use std::cmp::min;

use crate::config;
use crate::emergency_saves;
use crate::themes;
use crate::util::constants::{DEFAULT_LINE_LENGTH, MAXIMUM_LINE_LENGTH};
use crate::util::i18n::{i18n, i18n_f};
use crate::Application;
use editor_search_header_bar::EditorSearchHeaderBar;
use editor_text_view::{EditorTextView, BASE_MARGIN};
use font_size_selector::FontSizeSelector;
use preferences_dialog::PreferencesDialog;
use theme_selector::ThemeSelector;
use timed_revealer_notification::TimedRevealerNotification;

const SETTING_CHANGE_NOTIFICATION_DURATION: f32 = 3.0;
const LINE_LENGTH_STEP: i32 = 50;
const MARGIN_BELOW_CURSOR: f64 = 22.0;

mod imp {
    use super::*;
    use std::cell::Cell;

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/flash/Editor/ui/window.ui")]
    pub struct Window {
        #[template_child]
        pub toolbar_view: TemplateChild<adw::ToolbarView>,
        #[template_child]
        pub top_drag_bar: TemplateChild<gtk::WindowHandle>,
        #[template_child]
        pub search_revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub search_header_bar: TemplateChild<EditorSearchHeaderBar>,
        #[template_child]
        pub scrolled_window: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub textview: TemplateChild<EditorTextView>,
        #[template_child]
        pub menu_button: TemplateChild<gtk::MenuButton>,
        #[template_child]
        pub window_controls: TemplateChild<gtk::WindowControls>,
        #[template_child]
        pub timed_notification: TemplateChild<TimedRevealerNotification>,
        #[template_child]
        pub vim_revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub vim_mode_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub vim_command_bar_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub vim_command_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub vim_off_button: TemplateChild<gtk::Button>,

        pub font_size_selector: FontSizeSelector,
        pub theme_selector: ThemeSelector,
        pub paste_during_init: Cell<bool>,
        pub initialised: Cell<bool>,
        pub scroll_zoom_accum: Cell<f64>,
        pub settings: gio::Settings,
    }

    impl Default for Window {
        fn default() -> Self {
            Self {
                toolbar_view: Default::default(),
                top_drag_bar: Default::default(),
                search_revealer: Default::default(),
                search_header_bar: Default::default(),
                scrolled_window: Default::default(),
                textview: Default::default(),
                menu_button: Default::default(),
                window_controls: Default::default(),
                timed_notification: Default::default(),
                vim_revealer: Default::default(),
                vim_mode_label: Default::default(),
                vim_command_bar_label: Default::default(),
                vim_command_label: Default::default(),
                vim_off_button: Default::default(),
                font_size_selector: FontSizeSelector::new(),
                theme_selector: ThemeSelector::new(),
                paste_during_init: Cell::new(false),
                initialised: Cell::new(false),
                scroll_zoom_accum: Cell::new(0.0),
                settings: Application::default().settings(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "Window";
        type Type = super::Window;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();

            klass.install_action("win.show-preferences", None, move |win, _, _| {
                let is_visible = win
                    .visible_dialog()
                    .map(|d| d.downcast::<PreferencesDialog>().is_ok())
                    .unwrap_or(false);

                if !is_visible {
                    PreferencesDialog::new().present(Some(win));
                }
            });
            klass.install_action("win.close", None, move |win, _, _| {
                win.close();
            });
            klass.install_action("win.toggle-fullscreen", None, move |win, _, _| {
                if win.is_fullscreen() {
                    win.unfullscreen();
                } else {
                    win.fullscreen();
                }
            });
            klass.install_action("win.toggle-vim-mode", None, move |win, _, _| {
                let enabled = !win.imp().settings.boolean("vim-mode");
                let _ = win.imp().settings.set_boolean("vim-mode", enabled);
                if enabled {
                    win.notify_setting_change(&i18n("Vim mode enabled (Ctrl+Alt+V to toggle)"));
                } else {
                    win.notify_setting_change(&i18n("Vim mode disabled"));
                }
            });

            klass.install_action("win.increase-line-length", None, move |win, _, _| {
                win.increase_line_length();
            });
            klass.install_action("win.decrease-line-length", None, move |win, _, _| {
                win.decrease_line_length();
            });
            klass.install_action("win.toggle-line-length-limit", None, move |win, _, _| {
                win.toggle_line_length_limit();
            });

            klass.install_action("win.increase-font-size", None, move |win, _, _| {
                if win.imp().font_size_selector.increase() {
                    win.notify_font_size();
                }
            });
            klass.install_action("win.decrease-font-size", None, move |win, _, _| {
                if win.imp().font_size_selector.decrease() {
                    win.notify_font_size();
                }
            });
            klass.install_action("win.reset-font-size", None, move |win, _, _| {
                if win.imp().font_size_selector.reset() {
                    win.notify_font_size();
                }
            });
            klass.install_action("win.enter-search", None, move |win, _, _| {
                if win.imp().search_header_bar.active() {
                    win.imp().search_header_bar.refocus_search_and_select();
                } else {
                    win.enter_search(false, false);
                }
            });
            klass.install_action("win.go-back-or-cancel", None, move |win, _, _| {
                if win.imp().search_revealer.reveals_child() {
                    win.exit_search();
                }
            });
            klass.install_action("win.menu", None, move |win, _, _| {
                win.imp().menu_button.popup();
            });

            klass.install_action("editor-search.forward", None, move |win, _, _| {
                win.imp().search_header_bar.move_forward(None);
            });
            klass.install_action("editor-search.backward", None, move |win, _, _| {
                win.imp().search_header_bar.move_backward();
            });
            klass.install_action("editor-search.toggle-replace", None, move |win, _, _| {
                win.imp().search_header_bar.toggle_replace_visible();
            });
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[gtk::template_callbacks]
    impl Window {
        #[template_callback]
        fn on_vim_off_clicked(&self) {
            let _ = self.settings.set_boolean("vim-mode", false);
            self.obj().notify_setting_change(&i18n("Vim mode disabled"));
            self.textview.grab_focus();
        }

        #[template_callback]
        fn on_gesture_click(&self, _n_press: i32, x: f64, y: f64, gesture: &gtk::GestureClick) {
            if gesture.current_button() == 3 && !self.textview.buffer().has_selection() {
                self.textview.move_cursor(x, y);
            }
        }

        #[template_callback]
        fn on_search_resumed(&self) {
            self.obj().enter_search(true, false);
        }

        #[template_callback]
        fn on_search_opened_for_replace(&self) {
            self.obj().enter_search(false, true);
        }
    }

    impl ObjectImpl for Window {
        fn constructed(&self) {
            self.parent_constructed();
            let widget = self.obj();

            if config::is_development_build() {
                self.obj().add_css_class("devel");
            }

            widget.populate_menu();
            widget.setup_actions();
            widget.setup_settings();
            widget.setup_vim_ui();
            self.search_header_bar.setup(self.textview.get());
            widget.connect_signals();

            // Disable Escape search-cancel accel while search bar is hidden so Vim receives Escape
            widget.action_set_enabled("win.go-back-or-cancel", false);
        }
    }

    impl WidgetImpl for Window {}
    impl WindowImpl for Window {}
    impl ApplicationWindowImpl for Window {}
    impl AdwApplicationWindowImpl for Window {}
}

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Root, gtk::Native,
                    gtk::ShortcutManager, gio::ActionGroup, gio::ActionMap;
}

impl Window {
    pub fn new<P: IsA<gtk::Application>>(application: &P) -> Self {
        glib::Object::builder()
            .property("application", application)
            .build()
    }

    /// Update textview style scheme to match the active Flash theme
    pub fn apply_style(&self) {
        let theme = crate::Application::default().active_theme();
        let scheme = sourceview::StyleSchemeManager::default().scheme(theme.id);

        let buffer = self
            .imp()
            .textview
            .buffer()
            .downcast::<sourceview::Buffer>()
            .unwrap();
        buffer.set_style_scheme(scheme.as_ref());
    }

    pub fn text(&self) -> String {
        self.imp().textview.text()
    }

    pub fn set_text(&self, new_text: String) {
        self.imp().textview.buffer().set_property("text", new_text);
    }

    pub fn set_to_paste_during_init(&self) {
        self.imp().paste_during_init.replace(true);
    }

    fn populate_menu(&self) {
        let imp = self.imp();
        if let Some(popover) = imp.menu_button.popover().and_downcast::<gtk::PopoverMenu>() {
            popover.add_child(&imp.font_size_selector, "fontsize");
            popover.add_child(&imp.theme_selector, "theme");
        }
    }

    fn setup_actions(&self) {
        let imp = self.imp();

        self.add_action(&imp.settings.create_action("vim-mode"));

        let action = SimpleAction::new("replace-selection", None);
        action.connect_activate(clone!(
            #[weak(rename_to = this)]
            imp,
            #[upgrade_or_panic]
            move |_, _| {
                this.search_header_bar.replace_selection();
            }
        ));

        let action_group = SimpleActionGroup::new();
        action_group.add_action(&action);
        self.insert_action_group("editor-search", Some(&action_group));

        imp.search_header_bar
            .bind_property("can-replace", &action, "enabled")
            .sync_create()
            .build();
    }

    fn setup_vim_ui(&self) {
        let imp = self.imp();
        let enabled = imp.settings.boolean("vim-mode");
        imp.vim_revealer.set_reveal_child(enabled);

        imp.settings.connect_changed(
            Some("vim-mode"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |settings, _| {
                    let on = settings.boolean("vim-mode");
                    this.imp().vim_revealer.set_reveal_child(on);
                    this.refresh_vim_status();
                }
            ),
        );

        if let Some(vim_im) = imp.textview.vim_im() {
            vim_im.connect_command_bar_text_notify(clone!(
                #[weak(rename_to = this)]
                self,
                move |_| {
                    this.refresh_vim_status();
                }
            ));
            vim_im.connect_command_text_notify(clone!(
                #[weak(rename_to = this)]
                self,
                move |_| {
                    this.refresh_vim_status();
                }
            ));
            vim_im.connect_write(clone!(
                #[weak(rename_to = this)]
                self,
                move |_, _, _| {
                    let text = this.text();
                    let keep = this.imp().settings.int("emergency-recovery-files").max(10);
                    emergency_saves::save(keep, text);
                    this.notify_setting_change(&i18n("Saved snapshot to recovery folder"));
                }
            ));
            vim_im.connect_execute_command(clone!(
                #[weak(rename_to = this)]
                self,
                #[upgrade_or]
                false,
                move |_, cmd| this.handle_vim_command(cmd)
            ));
        }
        self.refresh_vim_status();
    }

    fn refresh_vim_status(&self) {
        let imp = self.imp();
        if !imp.settings.boolean("vim-mode") {
            imp.vim_mode_label.set_label("NORMAL");
            imp.vim_command_bar_label.set_label("");
            imp.vim_command_label.set_label("");
            return;
        }
        let Some(vim_im) = imp.textview.vim_im() else {
            return;
        };
        let bar = vim_im.command_bar_text().to_string();
        let pending = vim_im.command_text().to_string();

        let (badge, bar_display) = if bar.contains("INSERT") {
            ("INSERT", String::new())
        } else if bar.contains("REPLACE") {
            ("REPLACE", String::new())
        } else if bar.contains("VISUAL LINE") {
            ("V-LINE", String::new())
        } else if bar.contains("VISUAL BLOCK") {
            ("V-BLOCK", String::new())
        } else if bar.contains("VISUAL") {
            ("VISUAL", String::new())
        } else if bar.starts_with(':') {
            ("COMMAND", bar)
        } else if bar.starts_with('/') || bar.starts_with('?') {
            ("SEARCH", bar)
        } else {
            ("NORMAL", bar)
        };

        imp.vim_mode_label.set_label(badge);
        imp.vim_command_bar_label.set_label(&bar_display);
        imp.vim_command_label.set_label(&pending);
    }

    fn handle_vim_command(&self, raw_cmd: &str) -> bool {
        let cmd = raw_cmd.trim().trim_start_matches(':');
        match cmd {
            "q" | "q!" | "qa" | "qa!" => {
                self.close();
                true
            }
            "wq" | "wq!" | "x" => {
                let text = self.text();
                if !text.trim().is_empty() {
                    let keep = self.imp().settings.int("emergency-recovery-files").max(10);
                    emergency_saves::save(keep, text);
                }
                self.close();
                true
            }
            "w" => {
                let text = self.text();
                let keep = self.imp().settings.int("emergency-recovery-files").max(10);
                emergency_saves::save(keep, text);
                self.notify_setting_change(&i18n("Saved snapshot to recovery folder"));
                true
            }
            "new" | "enew" => {
                if let Some(app) = self.application() {
                    app.activate_action("create-window", None);
                }
                true
            }
            "set number" | "set nu" => {
                let _ = self.imp().settings.set_boolean("show-line-numbers", true);
                true
            }
            "set nonumber" | "set nonu" => {
                let _ = self.imp().settings.set_boolean("show-line-numbers", false);
                true
            }
            "vimoff" => {
                let _ = self.imp().settings.set_boolean("vim-mode", false);
                self.notify_setting_change(&i18n("Vim mode disabled"));
                true
            }
            _ => {
                if let Some(rest) = cmd
                    .strip_prefix("colorscheme ")
                    .or_else(|| cmd.strip_prefix("colo "))
                    .or_else(|| cmd.strip_prefix("theme "))
                {
                    let theme = themes::by_id(rest.trim());
                    let _ = self.imp().settings.set_string("color-theme", theme.id);
                    let variant = if theme.is_dark { "dark" } else { "light" };
                    let _ = self.imp().settings.set_string("style-variant", variant);
                    Application::default().apply_style();
                    self.notify_setting_change(&format!("Theme: {}", theme.name));
                    return true;
                }
                false
            }
        }
    }

    fn setup_settings(&self) {
        let imp = self.imp();

        let variant = imp.settings.value("window-size");
        let parts: Vec<i32> = variant
            .iter()
            .map(|item| item.get::<i32>().unwrap())
            .collect();
        if parts.len() == 2 {
            self.set_default_size(*parts.first().unwrap(), *parts.get(1).unwrap());
        }

        imp.settings
            .bind("show-close-button", &imp.window_controls.get(), "visible")
            .build();
        self.apply_style();
    }

    fn connect_signals(&self) {
        let imp = self.imp();

        self.connect_realize(|win| {
            if let Some(surface) = win.surface() {
                crate::win32::apply_window_icon(&surface);
            }
        });

        self.connect_close_request(clone!(
            #[weak(rename_to = this)]
            imp,
            #[upgrade_or_panic]
            move |window| {
                let width = window.default_size().0;
                let height = window.default_size().1;
                if !window.is_fullscreen() {
                    this.settings
                        .set_value(
                            "window-size",
                            &glib::Variant::array_from_fixed_array(&[width, height]),
                        )
                        .unwrap();
                }
                glib::Propagation::Proceed
            }
        ));

        self.connect_is_active_notify(clone!(
            #[weak(rename_to = this)]
            imp,
            #[upgrade_or_panic]
            move |_| {
                let widget = this.obj();
                if !widget.is_active() {
                    return;
                }
                widget.check_and_paste();
                this.initialised.replace(true);
            }
        ));

        self.connect_visible_dialog_notify(clone!(move |window| {
            let search_open = window.imp().search_revealer.reveals_child();
            window.action_set_enabled(
                "win.go-back-or-cancel",
                search_open && window.visible_dialog().is_none(),
            );
        }));

        self.connect_fullscreened_notify(clone!(move |window| {
            window
                .imp()
                .top_drag_bar
                .set_visible(!window.is_fullscreen());
        }));

        let buffer = self
            .imp()
            .textview
            .buffer()
            .downcast::<sourceview::Buffer>()
            .unwrap();

        buffer.connect_changed(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                glib::idle_add_local_once(clone!(
                    #[weak(rename_to = win)]
                    this,
                    move || win.check_and_scroll_for_cursor()
                ));
            }
        ));

        self.imp().menu_button.connect_active_notify(clone!(
            #[weak(rename_to = this)]
            imp,
            #[upgrade_or_panic]
            move |button| {
                if !button.is_active() {
                    this.textview.grab_focus();
                }
            }
        ));

        self.setup_ctrl_scroll_zoom();
    }

    /// Intercept Ctrl + Mouse Wheel / Touchpad Scroll in Capture phase to zoom editor font size
    fn setup_ctrl_scroll_zoom(&self) {
        let scroll_ctrl =
            gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        scroll_ctrl.set_propagation_phase(gtk::PropagationPhase::Capture);

        scroll_ctrl.connect_scroll(clone!(
            #[weak(rename_to = win)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |ctrl, _dx, dy| {
                if win.visible_dialog().is_some() {
                    return glib::Propagation::Proceed;
                }

                let state = ctrl.current_event_state();
                #[cfg(target_os = "macos")]
                let zoom_mod = state.intersects(
                    gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::META_MASK,
                );
                #[cfg(not(target_os = "macos"))]
                let zoom_mod = state.contains(gdk::ModifierType::CONTROL_MASK);

                if !zoom_mod {
                    win.imp().scroll_zoom_accum.set(0.0);
                    return glib::Propagation::Proceed;
                }

                if dy == 0.0 {
                    return glib::Propagation::Stop;
                }

                let threshold = match ctrl.unit() {
                    gdk::ScrollUnit::Surface => 28.0,
                    _ => 0.95,
                };

                let mut accum = win.imp().scroll_zoom_accum.get();
                // Reset accumulator immediately when scroll direction reverses
                if (accum > 0.0 && dy < 0.0) || (accum < 0.0 && dy > 0.0) {
                    accum = 0.0;
                }
                accum += dy;

                let mut changed = false;
                while accum <= -threshold {
                    if win.imp().font_size_selector.increase() {
                        changed = true;
                    }
                    accum = if dy.abs() >= threshold {
                        0.0
                    } else {
                        accum + threshold
                    };
                }
                while accum >= threshold {
                    if win.imp().font_size_selector.decrease() {
                        changed = true;
                    }
                    accum = if dy.abs() >= threshold {
                        0.0
                    } else {
                        accum - threshold
                    };
                }

                win.imp().scroll_zoom_accum.set(accum);
                if changed {
                    win.notify_font_size();
                }

                glib::Propagation::Stop
            }
        ));

        scroll_ctrl.connect_scroll_end(clone!(
            #[weak(rename_to = win)]
            self,
            move |_| {
                win.imp().scroll_zoom_accum.set(0.0);
            }
        ));

        self.add_controller(scroll_ctrl);
    }

    fn enter_search(&self, resuming: bool, for_replace: bool) {
        self.imp().search_header_bar.enter(resuming, for_replace);
        self.imp().search_revealer.set_reveal_child(true);
        self.action_set_enabled("win.go-back-or-cancel", true);
    }

    fn exit_search(&self) {
        let imp = self.imp();
        imp.textview.grab_focus();
        imp.search_revealer.set_reveal_child(false);
        imp.search_header_bar.exit();
        self.action_set_enabled("win.go-back-or-cancel", false);
    }

    pub fn notify_setting_change(&self, msg: &str) {
        self.imp()
            .timed_notification
            .show(msg, SETTING_CHANGE_NOTIFICATION_DURATION);
    }

    fn notify_line_length_change(&self, length: i32) {
        let msg = i18n_f("Line length now {}px", &[&length.to_string()]);
        self.notify_setting_change(msg.as_str());
    }

    fn notify_font_size(&self) {
        let size = self.imp().settings.int("font-size");
        let msg = i18n_f("Font size now {}pt", &[&size.to_string()]);
        self.notify_setting_change(msg.as_str())
    }

    fn increase_line_length(&self) {
        let imp = self.imp();
        let current_length = imp.settings.int("line-length");

        if current_length == MAXIMUM_LINE_LENGTH {
            self.notify_setting_change(&i18n("Line length limit already disabled"));
            return;
        }

        let new_length = current_length + LINE_LENGTH_STEP;
        if new_length < self.width() - 2 * BASE_MARGIN {
            imp.settings.set_int("line-length", new_length).unwrap();
            self.notify_line_length_change(new_length);
        } else {
            imp.settings
                .set_int("line-length", MAXIMUM_LINE_LENGTH)
                .unwrap();
            self.notify_setting_change(&i18n("Line length limit disabled"));
        }
    }

    fn decrease_line_length(&self) {
        let imp = self.imp();
        let current_length = imp.settings.int("line-length");

        let mut new_length = current_length - LINE_LENGTH_STEP;
        if current_length == MAXIMUM_LINE_LENGTH {
            new_length = min(self.width(), DEFAULT_LINE_LENGTH);
            imp.settings.set_int("line-length", new_length).unwrap();
            self.notify_line_length_change(new_length);
        } else if new_length >= LINE_LENGTH_STEP {
            imp.settings.set_int("line-length", new_length).unwrap();
            self.notify_line_length_change(new_length);
        }
    }

    fn toggle_line_length_limit(&self) {
        let imp = self.imp();
        let new_length = if imp.settings.int("line-length") == MAXIMUM_LINE_LENGTH {
            DEFAULT_LINE_LENGTH
        } else {
            MAXIMUM_LINE_LENGTH
        };
        imp.settings.set_int("line-length", new_length).unwrap();
    }

    fn check_and_paste(&self) {
        let imp = self.imp();
        if !imp.initialised.get() && imp.paste_during_init.get() {
            glib::spawn_future_local(clone!(
                #[weak(rename_to = this)]
                imp,
                async move {
                    #[cfg(windows)]
                    let clipboard = this.textview.clipboard();
                    #[cfg(not(windows))]
                    let clipboard = this.textview.primary_clipboard();
                    if let Ok(Some(text)) = clipboard.read_text_future().await {
                        this.textview.buffer().set_text(text.as_str());
                    }
                }
            ));
        }
    }

    fn check_and_scroll_for_cursor(&self) {
        let imp = self.imp();
        let buffer = self
            .imp()
            .textview
            .buffer()
            .downcast::<sourceview::Buffer>()
            .unwrap();
        let insert = buffer.iter_at_mark(&buffer.get_insert());

        let rect = imp.textview.iter_location(&insert);
        let adj = imp.scrolled_window.vadjustment();
        let lowest_visible: f64 = (imp.textview.top_margin() + rect.y() + rect.height()).into();
        let visible_below_cursor = adj.value() + adj.page_size() - lowest_visible;
        if visible_below_cursor < MARGIN_BELOW_CURSOR {
            let scroll_to = lowest_visible + MARGIN_BELOW_CURSOR - adj.page_size();
            adj.set_value(scroll_to);
        }
    }
}
