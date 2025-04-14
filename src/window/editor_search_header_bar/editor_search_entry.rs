// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use glib::subclass::Signal;
use gtk::{glib, prelude::*, subclass::prelude::*};

use crate::util::i18n::i18n_k;

mod imp {
    use super::*;
    use std::cell::Cell;
    use std::sync::LazyLock;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/editor_search_entry.ui")]
    pub struct EditorSearchEntry {
        #[template_child]
        pub text: TemplateChild<gtk::Text>,
        #[template_child]
        pub info: TemplateChild<gtk::Label>,
        pub occurrence_count: Cell<i32>,
        pub occurrence_position: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EditorSearchEntry {
        const NAME: &'static str = "EditorSearchEntry";
        type Type = super::EditorSearchEntry;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for EditorSearchEntry {
        fn constructed(&self) {
            self.parent_constructed();
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: LazyLock<Vec<Signal>> =
                LazyLock::new(|| vec![Signal::builder("activate").build()]);

            SIGNALS.as_ref()
        }
    }

    #[gtk::template_callbacks]
    impl EditorSearchEntry {
        #[template_callback]
        fn on_activate(&self) {
            self.obj().emit_by_name::<()>("activate", &[]);
        }
    }

    impl WidgetImpl for EditorSearchEntry {}
    impl BoxImpl for EditorSearchEntry {}
}

glib::wrapper! {
    pub struct EditorSearchEntry(ObjectSubclass<imp::EditorSearchEntry>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for EditorSearchEntry {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl EditorSearchEntry {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Set the number of search term occurrences
    pub fn set_occurrence_count(&self, count: i32) {
        self.imp().occurrence_count.set(count);
        self.update_position();
    }

    /// Set the current search term occurrence
    pub fn set_occurrence_position(&self, position: i32) {
        self.imp().occurrence_position.set(position);
        self.update_position()
    }

    /// Select and focus all text
    pub fn select_all_and_focus(&self) {
        let text = &self.imp().text;
        if text.text() != "" {
            text.select_region(0, -1);
        }
        text.grab_focus();
    }

    /// Fetch the text from the entry
    pub fn get_text(&self) -> String {
        self.imp().text.text().to_string()
    }

    /// Set the text on the entry
    pub fn set_text(&self, text: String) {
        self.imp().text.set_text(text.as_str())
    }

    /// Prepare entry for re-entering into search with `resuming` indicating whether search is
    /// being resumed
    pub fn prepare_entry_reentering(&self, resuming: bool) {
        let text = &self.imp().text;
        text.grab_focus();
        if resuming {
            text.set_position(-1);
        } else {
            text.select_region(0, -1);
        }
    }

    /// Fetch `Gtk.Text` widget
    pub fn text_widget(&self) -> &gtk::Text {
        &self.imp().text
    }

    fn update_position(&self) {
        let imp = self.imp();
        let occurrence_str = if imp.occurrence_count.get() == 0 {
            "".to_string()
        } else {
            let position_str = imp.occurrence_position.get().to_string();
            let count_str = imp.occurrence_count.get().to_string();
            i18n_k(
                // Translators: Description, {position} is the current position in {count} number
                // of search results
                "{position} of {count}",
                &[
                    ("position", position_str.as_str()),
                    ("count", count_str.as_str()),
                ],
            )
        };
        imp.info.set_label(occurrence_str.as_str());
    }
}
