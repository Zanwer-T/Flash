// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::subclass::prelude::{AdwDialogImpl, PreferencesDialogImpl};
use gio::prelude::{ActionMapExt, SettingsExt};
use glib::variant::{FromVariant, ToVariant};
use gtk::{gio, glib, glib::clone, prelude::*, subclass::prelude::*};

use crate::util::constants::{DEFAULT_EMERGENCY_FILES, DEFAULT_LINE_LENGTH, MAXIMUM_LINE_LENGTH};

mod imp {
    use super::*;
    use crate::{emergency_saves, Application};

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/preferences_dialog.ui")]
    pub struct PreferencesDialog {
        #[template_child]
        pub show_files_button: TemplateChild<gtk::Button>,
        pub settings: gio::Settings,
    }

    impl Default for PreferencesDialog {
        fn default() -> Self {
            Self {
                show_files_button: Default::default(),
                settings: Application::default().settings(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PreferencesDialog {
        const NAME: &'static str = "PreferencesDialog";
        type Type = super::PreferencesDialog;
        type ParentType = adw::PreferencesDialog;

        fn class_init(klass: &mut Self::Class) {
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
        fn on_show_recovery_files(&self) {
            emergency_saves::show_directory();
        }
    }

    impl ObjectImpl for PreferencesDialog {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_actions();
            self.obj().setup_settings();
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

    fn setup_actions(&self) {
        let imp = self.imp();
        let action_group = gio::SimpleActionGroup::new();
        action_group.add_action(&imp.settings.create_action("use-monospace-font"));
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
