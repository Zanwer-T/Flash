// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{gdk, gio, glib, glib::clone, prelude::*, subclass::prelude::*};
use sourceview5::{prelude::*, subclass::prelude::*};

use crate::{list_formatter, util::constants::MAXIMUM_LINE_LENGTH};

/// The base margin in pixels above which vertical and horizontal margins are built
pub const BASE_MARGIN: i32 = 36;
const MINIMUM_MARGIN: i32 = 10;

mod imp {
    use super::*;
    use crate::Application;
    use std::cell::{Cell, OnceCell, RefCell};

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/editor_text_view.ui")]
    pub struct EditorTextView {
        pub settings: gio::Settings,
        pub font_family: RefCell<String>,
        pub css_provider: gtk::CssProvider,
        pub line_length: Cell<i32>,
        pub spelling_checker: OnceCell<libspelling::Checker>,
        pub spelling_adapter: OnceCell<libspelling::TextBufferAdapter>,
    }

    impl Default for EditorTextView {
        fn default() -> Self {
            Self {
                settings: Application::default().settings(),
                font_family: RefCell::new("monospace".into()),
                css_provider: gtk::CssProvider::new(),
                line_length: Cell::new(-1),
                spelling_checker: OnceCell::default(),
                spelling_adapter: OnceCell::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EditorTextView {
        const NAME: &'static str = "EditorTextView";
        type Type = super::EditorTextView;
        type ParentType = sourceview5::View;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[gtk::template_callbacks]
    impl EditorTextView {
        #[template_callback]
        fn on_key_pressed(
            &self,
            keyval: gdk::Key,
            _keycode: u32,
            state: gdk::ModifierType,
        ) -> glib::Propagation {
            let widget = self.obj();
            let buffer = widget.buffer().downcast::<sourceview5::Buffer>().unwrap();
            if [gdk::Key::Return, gdk::Key::KP_Enter, gdk::Key::ISO_Enter].contains(&keyval) {
                if list_formatter::process_newline(&buffer) {
                    self.obj().track_cursor_in_viewport();
                    return glib::Propagation::Stop;
                }
            } else if [gdk::Key::Tab, gdk::Key::ISO_Left_Tab].contains(&keyval) {
                list_formatter::handle_tab(&buffer, state != gdk::ModifierType::SHIFT_MASK);
                return glib::Propagation::Stop;
            }

            glib::Propagation::Proceed
        }
    }

    impl ObjectImpl for EditorTextView {
        fn constructed(&self) {
            self.parent_constructed();

            gtk::style_context_add_provider_for_display(
                &self.obj().display(),
                &self.css_provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );

            self.obj().setup_settings();
            if self.settings.boolean("spelling-enabled") {
                self.obj().init_spellchecker();
            }
        }
    }

    impl WidgetImpl for EditorTextView {
        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.parent_size_allocate(width, height, baseline);
            self.obj().update_margins(width);
        }
    }

    impl ViewImpl for EditorTextView {}
    impl TextViewImpl for EditorTextView {}
}

glib::wrapper! {
    pub struct EditorTextView(ObjectSubclass<imp::EditorTextView>)
        @extends gtk::Widget, gtk::TextView, sourceview5::View,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Scrollable;
}

impl EditorTextView {
    /// Move the cursor to window coordinates `x` and `y`
    pub fn move_cursor(&self, x: f64, y: f64) {
        let (buffer_x, buffer_y) =
            self.window_to_buffer_coords(gtk::TextWindowType::Text, x as i32, y as i32);
        if let Some(click_iter) = self.iter_at_location(buffer_x, buffer_y) {
            self.buffer().place_cursor(&click_iter);
        }
    }

    /// Move scroll window to the insertion point
    pub fn jump_to_insertion_point(&self) {
        // This jump is used to avoid issues with height allocation in `scroll_to_mark` when the
        // buffer contains lines of varying height.
        let buffer = self.buffer();
        let insert_iter = buffer.iter_at_mark(&buffer.get_insert());
        let location = self.iter_location(&insert_iter);
        if let Some(adjustment) = self.vadjustment() {
            adjustment.set_value(location.y() as f64);
        }
    }

    /// Fetch buffer text
    pub fn text(&self) -> String {
        self.buffer().property::<glib::GString>("text").to_string()
    }

    /// Set buffer text
    pub fn set_text(&self, new_text: String) {
        self.buffer().set_text(new_text.as_str());
    }

    fn setup_settings(&self) {
        let imp = self.imp();
        self.update_font_family_from_setting();

        imp.settings.connect_changed(
            Some("font-size"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_settings, _| {
                    this.apply_font_style();
                }
            ),
        );
        imp.settings.connect_changed(
            Some("line-length"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_settings, _| {
                    let length = this.imp().settings.int("line-length");
                    log::info!("Line length now {length}px");
                    this.refresh_line_length_from_setting();
                }
            ),
        );
        imp.settings.connect_changed(
            Some("show-line-numbers"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |settings, _| {
                    this.set_show_line_numbers(settings.boolean("show-line-numbers"));
                }
            ),
        );
        imp.settings.connect_changed(
            Some("use-monospace-font"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_, _| {
                    this.update_font_family_from_setting();
                    this.apply_font_style();
                }
            ),
        );
        imp.settings.connect_changed(
            Some("spelling-enabled"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |settings, _| {
                    if settings.boolean("spelling-enabled") {
                        this.init_spellchecker();
                    } else if let Some(adapter) = this.imp().spelling_adapter.get() {
                        adapter.set_enabled(false);
                    }
                }
            ),
        );

        adw::StyleManager::default().connect_monospace_font_name_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                this.update_font_family_from_setting();
                this.apply_font_style();
            }
        ));
        adw::StyleManager::default().connect_document_font_name_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                this.update_font_family_from_setting();
                this.apply_font_style();
            }
        ));

        self.apply_font_style();
        self.refresh_line_length_from_setting();
        self.set_show_line_numbers(imp.settings.boolean("show-line-numbers"));
    }

    fn init_spellchecker(&self) {
        let imp = self.imp();
        let buffer = self.buffer().downcast::<sourceview5::Buffer>().unwrap();

        if let Some(adapter) = imp.spelling_adapter.get() {
            adapter.set_enabled(true);
            return;
        }

        let language_code: String;
        let preference_language = imp.settings.string("spelling-language");
        if !preference_language.is_empty() {
            language_code = preference_language.to_string();
            log::debug!(
                "Attempting to use spelling language from preference '{preference_language}'",
            );
        } else {
            language_code = if let Some(locale_default) = sys_locale::get_locale() {
                log::debug!(
                    "Attempting to use locale default spelling language '{locale_default}'"
                );
                locale_default
            } else {
                log::warn!("Failed to determine default locale, dropping back to en-US");
                "en-US".to_string()
            };
        }

        let checker = libspelling::Checker::default();
        checker.set_language(language_code.as_str());

        let adapter = libspelling::TextBufferAdapter::new(&buffer, &checker);
        let extra_menu = adapter.menu_model();

        self.set_extra_menu(Some(&extra_menu));
        self.insert_action_group("spelling", Some(&adapter));

        adapter.set_enabled(true);

        checker.connect_language_notify(clone!(
            #[weak(rename_to = this)]
            imp,
            move |_| {
                if let (Some(checker), Some(adapter)) =
                    (this.spelling_checker.get(), this.spelling_adapter.get())
                {
                    if let Some(language) = checker.language() {
                        log::debug!("Spelling language set to {language}");
                        this.settings
                            .set_string("spelling-language", language.as_str())
                            .expect("Failed to store language");
                        adapter.invalidate_all();
                    }
                }
            }
        ));

        imp.spelling_checker.set(checker).unwrap();
        imp.spelling_adapter.set(adapter).unwrap();

        if !preference_language.is_empty() {
            self.verify_preferred_language_in_use(preference_language.to_string());
        }
    }

    fn verify_preferred_language_in_use(&self, preferred: String) {
        let imp = self.imp();
        if let Some(checker) = imp.spelling_checker.get() {
            let mut preferred_language_in_use = false;
            if let Some(current_language) = checker.language() {
                if current_language == preferred {
                    preferred_language_in_use = true;
                }
            }
            if !preferred_language_in_use {
                log::warn!("Spelling language from preference '{preferred}' not found, clearing preference");
                imp.settings
                    .set_string("spelling-language", "")
                    .expect("Failed to clear language");

                log::info!("Available languages:");
                let provider = libspelling::Provider::default();
                let language_model = provider.list_languages();
                for i in 0..language_model.n_items() {
                    let item = language_model.item(i).unwrap();
                    let language_info = item.downcast::<libspelling::Language>().unwrap();
                    let name = language_info.name().unwrap();
                    let code = language_info.code().unwrap();
                    log::info!(" - {name} ({code:>5})");
                }
            }
        }
    }

    fn apply_font_style(&self) {
        let imp = self.imp();
        let size = imp.settings.int("font-size");

        let css = format!(
            r#"
        .editor-textview {{
            font-size: {}pt;
            font-family: {}, monospace;
        }}"#,
            size,
            imp.font_family.borrow(),
        );
        imp.css_provider.load_from_string(css.as_str());
    }

    fn update_font_family_from_setting(&self) {
        let imp = self.imp();
        let style_manager = adw::StyleManager::default();
        let font_name: String;
        let fallback_family: String;
        if imp.settings.boolean("use-monospace-font") {
            font_name = style_manager.monospace_font_name().to_string();
            fallback_family = String::from("monospace");
        } else {
            font_name = style_manager.document_font_name().to_string();
            fallback_family = String::from("sans-serif");
        };
        let font_description = gtk::pango::FontDescription::from_string(font_name.as_str());
        if let Some(family) = font_description.family() {
            imp.font_family.replace(family.to_string());
        } else {
            imp.font_family.replace(fallback_family);
        }
    }

    fn refresh_line_length_from_setting(&self) {
        let imp = self.imp();
        let length = imp.settings.int("line-length");
        let length_for_view = if length == MAXIMUM_LINE_LENGTH {
            -1
        } else {
            length
        };
        imp.line_length.set(length_for_view);
        self.queue_resize();
    }

    fn update_margins(&self, width: i32) {
        let y_margin: i32;
        let line_length = self.imp().line_length.get();

        // Update top and bottom margin
        let min_width_for_y_margin = 400;
        let max_width_for_y_margin = if line_length > 500 { line_length } else { 800 };
        if width <= min_width_for_y_margin {
            y_margin = MINIMUM_MARGIN;
        } else if width < max_width_for_y_margin {
            let value_range = (max_width_for_y_margin - min_width_for_y_margin) as f32;
            let y_range = (BASE_MARGIN - MINIMUM_MARGIN) as f32;
            let in_range = (width - min_width_for_y_margin) as f32;
            y_margin = MINIMUM_MARGIN + (in_range / value_range * y_range) as i32;
        } else {
            y_margin = BASE_MARGIN;
        }
        if self.top_margin() != y_margin {
            self.set_top_margin(y_margin);
            self.set_bottom_margin(y_margin);
        }

        // Update side margins
        if width < 1 {
            return;
        }
        let x_margin = if line_length > 0 && width - 2 * BASE_MARGIN > line_length {
            (width - line_length) / 2
        } else {
            y_margin
        };
        if self.left_margin() != x_margin {
            self.set_left_margin(x_margin);
            self.set_right_margin(x_margin);
        }
    }

    fn track_cursor_in_viewport(&self) {
        let buffer = self.buffer().downcast::<sourceview5::Buffer>().unwrap();
        let mark = buffer.get_insert();
        let insert_iter = buffer.iter_at_mark(&mark);
        let buffer_coords = self.iter_location(&insert_iter);
        let visible_rect = self.visible_rect();
        if buffer_coords.y() + buffer_coords.height() >= visible_rect.y() + visible_rect.height() {
            self.emit_move_viewport(gtk::ScrollStep::Steps, 1);
        }
    }
}
