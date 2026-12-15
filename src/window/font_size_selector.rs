// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{gio, glib, glib::clone, prelude::*, subclass::prelude::*};

use crate::{util::i18n::i18n_f, Application};

const VALID_SIZES: &[i32] = &[
    6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30, 34, 38, 44, 52,
];

fn nearest_size_index(size: i32) -> usize {
    VALID_SIZES
        .iter()
        .enumerate()
        .min_by_key(|(_, &s)| (s - size).abs())
        .map(|(idx, _)| idx)
        .unwrap_or(0)
}

mod imp {
    use super::*;

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/org/flash/Editor/ui/font_size_selector.ui")]
    pub struct FontSizeSelector {
        #[template_child]
        pub increase_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub decrease_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub label: TemplateChild<gtk::Label>,
        pub increase_action: gio::SimpleAction,
        pub decrease_action: gio::SimpleAction,
        pub settings: gio::Settings,
    }

    impl Default for FontSizeSelector {
        fn default() -> Self {
            Self {
                increase_button: Default::default(),
                decrease_button: Default::default(),
                label: Default::default(),
                increase_action: gio::SimpleAction::new("increase", None),
                decrease_action: gio::SimpleAction::new("decrease", None),
                settings: Application::default().settings(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FontSizeSelector {
        const NAME: &'static str = "FontSizeSelector";
        type Type = super::FontSizeSelector;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for FontSizeSelector {
        fn constructed(&self) {
            self.parent_constructed();
            let widget = self.obj();
            widget.setup_actions();
            widget.setup_settings();
        }
    }

    impl WidgetImpl for FontSizeSelector {}
    impl BoxImpl for FontSizeSelector {}
}

glib::wrapper! {
    pub struct FontSizeSelector(ObjectSubclass<imp::FontSizeSelector>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for FontSizeSelector {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl FontSizeSelector {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Increase font size; returns true if the font size changed
    pub fn increase(&self) -> bool {
        if !self.imp().increase_action.is_enabled() {
            return false;
        }

        self.move_one_slot(true)
    }

    /// Decrease font size; returns true if the font size changed
    pub fn decrease(&self) -> bool {
        if !self.imp().decrease_action.is_enabled() {
            return false;
        }

        self.move_one_slot(false)
    }

    /// Reset to default font size
    pub fn reset(&self) -> bool {
        let imp = self.imp();
        if let Some(setting_default) = imp.settings.default_value("font-size") {
            let setting_default = setting_default.get::<i32>().unwrap();
            let current = imp.settings.int("font-size");
            if current != setting_default {
                imp.settings.set_int("font-size", setting_default).unwrap();
                return true;
            }
        }
        false
    }

    fn setup_actions(&self) {
        let imp = self.imp();
        imp.increase_action.connect_activate(clone!(
            #[weak(rename_to = this)]
            self,
            #[upgrade_or_panic]
            move |_, _| {
                this.increase();
            }
        ));

        imp.decrease_action.connect_activate(clone!(
            #[weak(rename_to = this)]
            self,
            #[upgrade_or_panic]
            move |_, _| {
                this.decrease();
            }
        ));

        let action_group = gio::SimpleActionGroup::new();
        action_group.add_action(&imp.increase_action);
        action_group.add_action(&imp.decrease_action);
        self.insert_action_group("font-size-selector", Some(&action_group));
    }

    fn setup_settings(&self) {
        self.imp().settings.connect_changed(
            Some("font-size"),
            clone!(
                #[weak(rename_to = this)]
                self,
                move |_, _| {
                    this.refresh_from_setting();
                }
            ),
        );
        self.refresh_from_setting();
    }

    fn move_one_slot(&self, up: bool) -> bool {
        let settings = Application::default().settings();
        let size = settings.int("font-size");
        let index = nearest_size_index(size);
        let new_index = if up {
            if index + 1 >= VALID_SIZES.len() {
                return false;
            }
            index + 1
        } else {
            if index == 0 {
                return false;
            }
            index - 1
        };
        let target = VALID_SIZES[new_index];
        if target == size {
            return false;
        }
        let _ = settings.set_int("font-size", target);
        true
    }

    fn refresh_from_setting(&self) {
        let imp = self.imp();
        let size = Application::default().settings().int("font-size");
        // Translators: Description of font size, {} is a number
        let msg = i18n_f("{}pt", &[&size.to_string()]);
        imp.label.set_label(msg.as_str());

        let index = nearest_size_index(size);
        imp.increase_action
            .set_enabled(index + 1 < VALID_SIZES.len());
        imp.decrease_action.set_enabled(index > 0);
    }
}
