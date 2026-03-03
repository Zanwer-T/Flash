/* mod.rs
 *
 * SPDX-FileCopyrightText: 2024 Chris Heywood
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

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
use crate::util::constants::{DEFAULT_LINE_LENGTH, MAXIMUM_LINE_LENGTH};
use crate::util::i18n::{i18n, i18n_f};
use crate::{util::time::epoch_seconds, Application};
use editor_search_header_bar::EditorSearchHeaderBar;
use editor_text_view::{EditorTextView, BASE_MARGIN};
use font_size_selector::FontSizeSelector;
use preferences_dialog::PreferencesDialog;
use theme_selector::ThemeSelector;
use timed_revealer_notification::TimedRevealerNotification;

const MENU_BUTTON_SHOWN_DURATION: u64 = 4;
const MENU_BUTTON_SHOWN_INIT_DURATION: u64 = 2;
const SETTING_CHANGE_NOTIFICATION_DURATION: f32 = 3.0;
const LINE_LENGTH_STEP: i32 = 50;
const MARGIN_BELOW_CURSOR: f64 = 22.0;
const BUTTONS_REVEAL_ABOVE_PX: f64 = 60.0;

// TODO doc
// Application window

mod imp {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/window.ui")]
    pub struct Window {
        // Template widgets
        #[template_child]
        pub toolbar_view: TemplateChild<adw::ToolbarView>,
        #[template_child]
        pub search_header_bar: TemplateChild<EditorSearchHeaderBar>,
        #[template_child]
        pub scrolled_window: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub textview: TemplateChild<EditorTextView>,
        #[template_child]
        pub revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub menu_button: TemplateChild<gtk::MenuButton>,
        #[template_child]
        pub close_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub timed_notification: TemplateChild<TimedRevealerNotification>,

        pub font_size_selector: FontSizeSelector,
        pub theme_selector: ThemeSelector,
        pub paste_during_init: Cell<bool>,
        pub initialised: Cell<bool>,
        pub settings: gio::Settings,
        pub timeout_source_id: RefCell<Option<glib::SourceId>>,
        pub motion_during_menu_hide_timeout: RefCell<Option<f64>>,
    }

    impl Default for Window {
        fn default() -> Self {
            Self {
                toolbar_view: Default::default(),
                search_header_bar: Default::default(),
                scrolled_window: Default::default(),
                textview: Default::default(),
                revealer: Default::default(),
                menu_button: Default::default(),
                close_button: Default::default(),
                timed_notification: Default::default(),
                font_size_selector: FontSizeSelector::new(),
                theme_selector: ThemeSelector::new(),
                paste_during_init: Cell::new(false),
                initialised: Cell::new(false),
                settings: Application::default().settings(),
                timeout_source_id: RefCell::default(),
                motion_during_menu_hide_timeout: RefCell::default(),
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
                win.imp().font_size_selector.increase();
                win.notify_font_size();
            });
            klass.install_action("win.decrease-font-size", None, move |win, _, _| {
                win.imp().font_size_selector.decrease();
                win.notify_font_size();
            });
            klass.install_action("win.reset-font-size", None, move |win, _, _| {
                if win.imp().font_size_selector.reset() {
                    win.notify_font_size();
                }
            });
            klass.install_action("win.enter-search", None, move |win, _, _| {
                if win.imp().search_header_bar.active() {
                    log::debug!("Refocusing and selecting search");
                    win.imp().search_header_bar.refocus_search_and_select();
                } else {
                    log::debug!("Entering search");
                    let resuming = false;
                    let for_replace = false;
                    win.enter_search(resuming, for_replace);
                }
            });
            klass.install_action("win.go-back-or-cancel", None, move |win, _, _| {
                if win.imp().toolbar_view.reveals_top_bars() {
                    win.exit_search();
                }
            });
            klass.install_action("win.menu", None, move |win, _, _| {
                let imp = win.imp();
                if !imp.revealer.reveals_child() {
                    imp.revealer.set_reveal_child(true);
                }
                imp.menu_button.popup();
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
        fn on_motion(&self, _x: f64, y: f64) {
            let widget = self.obj();
            if self.toolbar_view.reveals_top_bars() {
                return;
            }

            if y < BUTTONS_REVEAL_ABOVE_PX {
                widget.reveal_buttons();
            }
        }

        #[template_callback]
        fn on_window_close_clicked(&self) {
            self.obj().close();
        }

        #[template_callback]
        fn on_gesture_click(&self, _n_press: i32, x: f64, y: f64, gesture: &gtk::GestureClick) {
            if gesture.current_button() == 1 {
                if self.revealer.reveals_child() && !self.menu_button.is_active() {
                    self.obj().hide_buttons();
                }
            } else if gesture.current_button() == 3 {
                // For libspelling we need to move the cursor manually before showing the popup, but we
                // avoid doing that when there's a selection.
                if !self.textview.buffer().has_selection() {
                    self.textview.move_cursor(x, y);
                }
            }
        }

        #[template_callback]
        fn on_search_resumed(&self) {
            let resuming = true;
            let for_replace = false;
            self.obj().enter_search(resuming, for_replace);
        }

        #[template_callback]
        fn on_search_opened_for_replace(&self) {
            let resuming = false;
            let for_replace = true;
            self.obj().enter_search(resuming, for_replace);
        }

        #[template_callback]
        fn on_key_pressed(
            &self,
            keyval: gdk::Key,
            _keycode: u32,
            _state: gdk::ModifierType,
        ) -> glib::Propagation {
            let widget = self.obj();

            if !self.revealer.reveals_child() {
                return glib::Propagation::Proceed;
            }

            if [
                gdk::Key::Tab,
                gdk::Key::ISO_Left_Tab,
                gdk::Key::Alt_L,
                gdk::Key::Alt_R,
                gdk::Key::Meta_L,
                gdk::Key::Meta_R,
                gdk::Key::Control_L,
                gdk::Key::Control_R,
                gdk::Key::Shift_L,
                gdk::Key::Shift_R,
            ]
            .contains(&keyval)
            {
                return glib::Propagation::Proceed;
            }

            if !self.menu_button.is_active() {
                widget.hide_buttons();
            }

            glib::Propagation::Proceed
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
            self.search_header_bar.setup(self.textview.get());
            widget.connect_signals();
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

    /// Update textview style for dark mode and high contrast
    pub fn apply_style(&self) {
        let manager = adw::StyleManager::default();
        let id_base = if manager.is_high_contrast() {
            "buffer-high-contrast"
        } else {
            "buffer"
        };
        let dark_id = format!("{id_base}-dark");
        let scheme_id = if manager.is_dark() {
            dark_id.as_str()
        } else {
            id_base
        };
        let scheme = sourceview::StyleSchemeManager::default().scheme(scheme_id);

        let buffer = self
            .imp()
            .textview
            .buffer()
            .downcast::<sourceview::Buffer>()
            .unwrap();
        buffer.set_style_scheme(scheme.as_ref());
    }

    /// Fetch the buffer contents
    pub fn text(&self) -> String {
        self.imp().textview.text()
    }

    /// Set the buffer's contents
    pub fn set_text(&self, new_text: String) {
        self.imp().textview.buffer().set_property("text", new_text);
    }

    /// Set the buffer to paste from the clipboard upon initialisation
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
        let action = SimpleAction::new("replace-selection", None);

        action.connect_activate(clone!(
            #[weak(rename_to = this)]
            imp,
            #[upgrade_or_panic]
            move |_, _| {
                log::debug!("Replace selection");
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

    fn setup_settings(&self) {
        let imp = self.imp();

        // Using an "ai" schema variant for window size, reflecting Buffer's earlier days in Python
        // where unwrapping the array is a little cleaner.
        let variant = imp.settings.value("window-size");
        let parts: Vec<i32> = variant
            .iter()
            .map(|item| item.get::<i32>().unwrap())
            .collect();
        if parts.len() == 2 {
            self.set_default_size(*parts.first().unwrap(), *parts.get(1).unwrap());
        }

        imp.settings
            .bind("show-close-button", &imp.close_button.get(), "visible")
            .build();
        self.apply_style();
    }

    fn connect_signals(&self) {
        let imp = self.imp();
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
                widget.reveal_buttons();
                widget.check_and_paste();
                this.initialised.replace(true);
            }
        ));

        self.connect_visible_dialog_notify(clone!(move |window| {
            window.action_set_enabled("win.go-back-or-cancel", window.visible_dialog().is_none());
        }));

        self.connect_fullscreened_notify(clone!(move |window| {
            if window.is_fullscreen() {
                window.hide_buttons();
            } else {
                window.reveal_buttons();
            }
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
                let widget = this.obj();
                if button.is_active() {
                    if let Some(source_id) = this.timeout_source_id.take() {
                        source_id.remove();
                        this.timeout_source_id.replace(None);
                    }
                    this.motion_during_menu_hide_timeout.replace(None);
                } else {
                    this.textview.grab_focus();
                    widget.hide_buttons();
                }
            }
        ));
    }

    fn enter_search(&self, resuming: bool, for_replace: bool) {
        self.imp().search_header_bar.enter(resuming, for_replace);
        self.imp().toolbar_view.set_reveal_top_bars(true);
        if self.imp().revealer.reveals_child() {
            self.hide_buttons();
        }
    }

    fn exit_search(&self) {
        let imp = self.imp();
        imp.textview.grab_focus();
        imp.toolbar_view.set_reveal_top_bars(false);
        imp.search_header_bar.exit();
    }

    fn reveal_buttons(&self) {
        let imp = self.imp();
        if !imp.revealer.reveals_child() {
            imp.revealer.set_reveal_child(true);
        }
        if imp.timeout_source_id.borrow().is_some() {
            imp.motion_during_menu_hide_timeout
                .replace(Some(epoch_seconds()));
        } else if !imp.menu_button.is_active() {
            let duration = if imp.initialised.get() {
                MENU_BUTTON_SHOWN_DURATION
            } else {
                MENU_BUTTON_SHOWN_INIT_DURATION
            };

            let source_id = glib::timeout_add_local_once(
                std::time::Duration::from_millis(duration * 1000),
                clone!(
                    #[weak(rename_to = window)]
                    self,
                    move || window.hide_buttons_if_no_motion()
                ),
            );
            imp.timeout_source_id.replace(Some(source_id));
        }
    }

    fn hide_buttons(&self) {
        let imp = self.imp();
        if let Some(source_id) = imp.timeout_source_id.take() {
            source_id.remove();
            imp.timeout_source_id.replace(None);
        }
        imp.motion_during_menu_hide_timeout.replace(None);
        imp.revealer.set_reveal_child(false);
    }

    fn hide_buttons_if_no_motion(&self) {
        let imp = self.imp();
        if let Some(timestamp) = imp.motion_during_menu_hide_timeout.borrow().as_ref() {
            let elapsed = epoch_seconds() - timestamp;
            let remainder = MENU_BUTTON_SHOWN_DURATION as f64 - elapsed;
            if remainder > 0.0 {
                let duration_ms = (remainder * 1000.0) as u64;
                let source_id = glib::timeout_add_local_once(
                    std::time::Duration::from_millis(duration_ms),
                    clone!(
                        #[weak(rename_to = window)]
                        self,
                        move || window.hide_buttons_if_no_motion()
                    ),
                );
                imp.timeout_source_id.replace(Some(source_id));
                return;
            }
        }

        self.hide_buttons();
    }

    fn notify_setting_change(&self, msg: &str) {
        self.imp()
            .timed_notification
            .show(msg, SETTING_CHANGE_NOTIFICATION_DURATION);
    }

    fn notify_line_length_change(&self, length: i32) {
        // Translators: Description, notification, {0} is a number
        let msg = i18n_f("Line length now {}px", &[&length.to_string()]);
        self.notify_setting_change(msg.as_str());
    }

    fn notify_font_size(&self) {
        let size = self.imp().settings.int("font-size");
        // Translators: Description, notification, {} is a number
        let msg = i18n_f("Font size now {}pt", &[&size.to_string()]);
        self.notify_setting_change(msg.as_str())
    }

    fn increase_line_length(&self) {
        log::debug!("Increase line length");
        let imp = self.imp();
        let current_length = imp.settings.int("line-length");

        if current_length == MAXIMUM_LINE_LENGTH {
            // Translators: Description, notification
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
            // Translators: Description, notification
            self.notify_setting_change(&i18n("Line length limit disabled"));
        }
    }

    fn decrease_line_length(&self) {
        log::debug!("Decrease line length");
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
        log::debug!("Toggle line length limit");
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
