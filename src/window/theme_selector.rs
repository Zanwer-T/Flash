// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-FileCopyrightText: 2026 Flash Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{gio, glib, glib::clone, prelude::*, subclass::prelude::*};

mod imp {
    use super::*;
    use crate::Application;

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/flash/Editor/ui/theme_selector.ui")]
    pub struct ThemeSelector {
        #[template_child]
        pub follow: TemplateChild<gtk::CheckButton>,
        #[template_child]
        pub light: TemplateChild<gtk::CheckButton>,
        #[template_child]
        pub dark: TemplateChild<gtk::CheckButton>,
        pub settings: gio::Settings,
    }

    impl Default for ThemeSelector {
        fn default() -> Self {
            Self {
                follow: Default::default(),
                light: Default::default(),
                dark: Default::default(),
                settings: Application::default().settings(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ThemeSelector {
        const NAME: &'static str = "ThemeSelector";
        type Type = super::ThemeSelector;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ThemeSelector {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_settings();
        }
    }

    #[gtk::template_callbacks]
    impl ThemeSelector {
        #[template_callback]
        fn on_option_selected(&self) {
            let name = if self.light.is_active() {
                "light"
            } else if self.dark.is_active() {
                "dark"
            } else if self.follow.is_active() {
                "follow"
            } else {
                ""
            };
            if name.is_empty() {
                return;
            }
            if self.settings.string("style-variant") != name {
                let _ = self.settings.set_string("style-variant", name);
                let current_theme = crate::themes::by_id(&self.settings.string("color-theme"));
                if name == "light" && current_theme.is_dark {
                    let _ = self.settings.set_string("color-theme", "flash-grenade");
                } else if name == "dark" && !current_theme.is_dark {
                    let _ = self.settings.set_string("color-theme", "one-dark-pro");
                }
            }
            Application::default().apply_style();
        }
    }

    impl WidgetImpl for ThemeSelector {}
    impl BoxImpl for ThemeSelector {}
}

glib::wrapper! {
    pub struct ThemeSelector(ObjectSubclass<imp::ThemeSelector>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for ThemeSelector {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl ThemeSelector {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    fn setup_settings(&self) {
        self.imp().settings.connect_changed(
            Some("style-variant"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_settings, _| {
                    this.refresh_from_setting();
                }
            ),
        );
        self.refresh_from_setting();
    }

    fn refresh_from_setting(&self) {
        let imp = self.imp();
        match imp.settings.string("style-variant").as_str() {
            "follow" => imp.follow.get().set_active(true),
            "light" => imp.light.get().set_active(true),
            _ => imp.dark.get().set_active(true),
        }
    }
}
