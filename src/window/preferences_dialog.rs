// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-FileCopyrightText: 2026 Flash Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::{AdwDialogImpl, PreferencesDialogImpl};
use gio::prelude::{ActionMapExt, SettingsExt};
use glib::variant::{FromVariant, ToVariant};
use gtk::{gio, glib, glib::clone, subclass::prelude::*};
use sourceview::prelude::*;

use crate::themes;
use crate::util::constants::{DEFAULT_EMERGENCY_FILES, DEFAULT_LINE_LENGTH, MAXIMUM_LINE_LENGTH};

const PREVIEW_MARKDOWN: &str = "# Markdown\n\
 1. Numbered Lists\n\
 * Unnumbered and [Links](https://flash.editor)\n\
 * `Preformatted Text`\n\
 * _Emphasis_ or *Emphasis* **Combined**\n\
> Block quotes too!";

mod imp {
    use super::*;
    use crate::{emergency_saves, Application};

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/flash/Editor/ui/preferences_dialog.ui")]
    pub struct PreferencesDialog {
        #[template_child]
        pub source_view: TemplateChild<sourceview::View>,
        #[template_child]
        pub buffer: TemplateChild<sourceview::Buffer>,
        #[template_child]
        pub scheme_group: TemplateChild<gtk::FlowBox>,
        #[template_child]
        pub show_files_button: TemplateChild<gtk::Button>,
        pub settings: gio::Settings,
        pub dark_handler: RefCell<Option<glib::SignalHandlerId>>,
    }

    impl Default for PreferencesDialog {
        fn default() -> Self {
            Self {
                source_view: Default::default(),
                buffer: Default::default(),
                scheme_group: Default::default(),
                show_files_button: Default::default(),
                settings: Application::default().settings(),
                dark_handler: RefCell::new(None),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PreferencesDialog {
        const NAME: &'static str = "PreferencesDialog";
        type Type = super::PreferencesDialog;
        type ParentType = adw::PreferencesDialog;

        fn class_init(klass: &mut Self::Class) {
            sourceview::View::ensure_type();
            sourceview::Buffer::ensure_type();
            sourceview::StyleSchemePreview::ensure_type();

            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[gtk::template_callbacks]
    impl PreferencesDialog {
        #[template_callback]
        fn style_scheme_activated_cb(
            &self,
            child: &gtk::FlowBoxChild,
            _flow_box: &gtk::FlowBox,
        ) {
            if let Some(preview) = child.child() {
                preview.activate();
            }
        }

        #[template_callback]
        fn on_show_recovery_files(&self) {
            emergency_saves::show_directory();
        }
    }

    impl ObjectImpl for PreferencesDialog {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_preview();
            obj.setup_themes();
            obj.setup_actions();
            obj.setup_settings();
        }

        fn dispose(&self) {
            if let Some(h) = self.dark_handler.borrow_mut().take() {
                adw::StyleManager::default().disconnect(h);
            }
            self.dispose_template();
        }
    }

    impl WidgetImpl for PreferencesDialog {}
    impl AdwDialogImpl for PreferencesDialog {}
    impl PreferencesDialogImpl for PreferencesDialog {}
}

glib::wrapper! {
    pub struct PreferencesDialog(ObjectSubclass<imp::PreferencesDialog>)
        @extends gtk::Widget, adw::Dialog, adw::PreferencesDialog,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for PreferencesDialog {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl PreferencesDialog {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    fn setup_preview(&self) {
        let imp = self.imp();
        let lm = sourceview::LanguageManager::default();
        let md_lang = lm.language("markdown");

        imp.buffer.set_text(PREVIEW_MARKDOWN);
        imp.buffer.set_language(md_lang.as_ref());
        imp.buffer.set_highlight_syntax(md_lang.is_some());
        if let Some(iter) = imp.buffer.iter_at_line(3) {
            imp.buffer.select_range(&iter, &iter);
        }

        imp.settings
            .bind("show-line-numbers", &*imp.source_view, "show-line-numbers")
            .flags(gio::SettingsBindFlags::GET)
            .build();
        imp.settings
            .bind("use-monospace-font", &*imp.source_view, "monospace")
            .flags(gio::SettingsBindFlags::GET)
            .build();
    }

    fn setup_themes(&self) {
        let imp = self.imp();
        let sm = sourceview::StyleSchemeManager::default();

        while let Some(child) = imp.scheme_group.first_child() {
            imp.scheme_group.remove(&child);
        }

        // Populate Text Sword-style GtkSourceStyleSchemePreview cards for Flash Grenade + Top 10
        for theme in themes::THEMES {
            let Some(scheme) = sm.scheme(theme.id) else {
                continue;
            };
            let preview = sourceview::StyleSchemePreview::new(&scheme);
            preview.set_action_name(Some("app.select-theme"));
            preview.set_action_target_value(Some(&theme.id.to_variant()));
            imp.scheme_group.insert(&preview, -1);
        }

        for key in ["color-theme", "style-variant"] {
            imp.settings.connect_changed(
                Some(key),
                clone!(
                    #[weak(rename_to = this)]
                    self,
                    move |_, _| this.update_style_scheme_selection()
                ),
            );
        }

        let dark_handler = adw::StyleManager::default().connect_dark_notify(clone!(
            #[weak(rename_to = this)]
            self,
            move |_| this.update_style_scheme_selection()
        ));
        *imp.dark_handler.borrow_mut() = Some(dark_handler);

        self.update_style_scheme_selection();
    }

    fn update_style_scheme_selection(&self) {
        let imp = self.imp();
        let active_id = crate::Application::default().active_theme().id;

        let mut child = imp.scheme_group.first_child();
        while let Some(w) = child {
            if let Ok(fb_child) = w.clone().downcast::<gtk::FlowBoxChild>() {
                if let Some(preview) = fb_child
                    .child()
                    .and_then(|c| c.downcast::<sourceview::StyleSchemePreview>().ok())
                {
                    let scheme = preview.scheme();
                    let selected = scheme.id().as_str() == active_id;
                    preview.set_selected(selected);
                    if selected {
                        imp.buffer.set_style_scheme(Some(&scheme));
                    }
                }
            }
            child = w.next_sibling();
        }
    }

    fn setup_actions(&self) {
        let imp = self.imp();
        let action_group = gio::SimpleActionGroup::new();
        action_group.add_action(&imp.settings.create_action("use-monospace-font"));
        action_group.add_action(&imp.settings.create_action("vim-mode"));
        action_group.add_action(&imp.settings.create_action("spelling-enabled"));
        action_group.add_action(&imp.settings.create_action("quit-closes-window"));
        action_group.add_action(&imp.settings.create_action("show-close-button"));
        action_group.add_action(&imp.settings.create_action("show-line-numbers"));

        let mut init_state = imp.settings.int("line-length") < MAXIMUM_LINE_LENGTH;
        let line_length_action =
            gio::SimpleAction::new_stateful("line-length", None, &init_state.to_variant());

        line_length_action.connect_change_state(clone!(
            #[weak(rename_to = this)]
            self,
            move |action, state| {
                action.set_state(state.unwrap());

                if let Some(state) = state.and_then(bool::from_variant) {
                    let new_value = if state {
                        DEFAULT_LINE_LENGTH
                    } else {
                        MAXIMUM_LINE_LENGTH
                    };
                    this.imp()
                        .settings
                        .set_int("line-length", new_value)
                        .unwrap();
                }
            }
        ));
        action_group.add_action(&line_length_action);

        init_state = imp.settings.int("emergency-recovery-files") > 0;
        let files_action = gio::SimpleAction::new_stateful(
            "emergency-recovery-files",
            None,
            &init_state.to_variant(),
        );

        files_action.connect_change_state(clone!(
            #[weak(rename_to = this)]
            self,
            move |action, state| {
                action.set_state(state.unwrap());

                if let Some(state) = state.and_then(bool::from_variant) {
                    let new_value = if state { DEFAULT_EMERGENCY_FILES } else { 0 };
                    this.imp()
                        .settings
                        .set_int("emergency-recovery-files", new_value)
                        .unwrap();
                    this.imp().show_files_button.set_sensitive(state);
                }
            }
        ));
        action_group.add_action(&files_action);

        self.insert_action_group("preferences", Some(&action_group));
    }

    fn setup_settings(&self) {
        let imp = self.imp();
        let files = imp.settings.int("emergency-recovery-files");
        imp.show_files_button.set_sensitive(files > 0);
    }
}
