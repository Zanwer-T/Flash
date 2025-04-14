// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

mod editor_search_entry;

use gtk::{glib, glib::clone, prelude::*, subclass::prelude::*};
use sourceview5::prelude::{BufferExt, SearchSettingsExt};

use super::editor_text_view::EditorTextView;

mod imp {
    use super::*;
    use glib::{subclass::Signal, Properties};
    use std::cell::{Cell, OnceCell, RefCell};
    use std::sync::LazyLock;

    use editor_search_entry::EditorSearchEntry;

    #[derive(Debug, Default, gtk::CompositeTemplate, Properties)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/editor_search_header_bar.ui")]
    #[properties(wrapper_type = super::EditorSearchHeaderBar)]
    pub struct EditorSearchHeaderBar {
        #[template_child]
        pub search_entry: TemplateChild<EditorSearchEntry>,
        #[template_child]
        pub backward_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub forward_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub replace_entry: TemplateChild<gtk::Entry>,
        #[template_child]
        pub replace_toggle: TemplateChild<gtk::ToggleButton>,
        #[property(get, set)]
        active: Cell<bool>,
        #[property(get, set)]
        can_replace: Cell<bool>,
        pub sourceview: OnceCell<EditorTextView>,
        pub context: RefCell<Option<sourceview5::SearchContext>>,
        pub settings: sourceview5::SearchSettings,
        pub offset_when_entered: Cell<i32>,
        pub restarting_with_nonempty_term: Cell<bool>,
        pub avoid_jumping_during_replace: Cell<bool>,
        pub context_signal_handler_id: RefCell<Option<glib::SignalHandlerId>>,
        pub cursor_signal_handler_id: RefCell<Option<glib::SignalHandlerId>>,
        pub current_match_tag: RefCell<Option<gtk::TextTag>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EditorSearchHeaderBar {
        const NAME: &'static str = "EditorSearchHeaderBar";
        type Type = super::EditorSearchHeaderBar;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for EditorSearchHeaderBar {
        fn constructed(&self) {
            self.parent_constructed();

            self.settings.set_wrap_around(true);
            let text_widget = self.search_entry.text_widget();
            text_widget
                .bind_property("text", &self.settings, "search-text")
                .build();

            text_widget.connect_text_notify(clone!(
                #[weak(rename_to = this)]
                self,
                move |_| this.obj().on_search_text_changed()
            ));

            self.revealer
                .bind_property("child-revealed", &self.replace_toggle.get(), "active")
                .sync_create()
                .build();
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| {
                vec![
                    Signal::builder("resumed").build(),
                    Signal::builder("open-for-replace").build(),
                ]
            });

            SIGNALS.as_ref()
        }
    }

    #[gtk::template_callbacks]
    impl EditorSearchHeaderBar {
        #[template_callback]
        fn on_search_entry_activate(&self) {
            self.obj().move_forward(None);
        }

        #[template_callback]
        fn on_replace_entry_activate(&self) {
            if self.can_replace.get() {
                self.obj().replace_selection();
            }
        }
    }

    impl WidgetImpl for EditorSearchHeaderBar {}
    impl BoxImpl for EditorSearchHeaderBar {}
}

glib::wrapper! {
    pub struct EditorSearchHeaderBar(ObjectSubclass<imp::EditorSearchHeaderBar>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for EditorSearchHeaderBar {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl EditorSearchHeaderBar {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    pub fn setup(&self, sourceview: EditorTextView) {
        self.imp().sourceview.set(sourceview).unwrap();
    }

    /// Grab focus to search entry and select any text
    pub fn refocus_search_and_select(&self) {
        self.imp().search_entry.select_all_and_focus();
    }

    /// Enter search, `for_replace` is true when opening for a ctrl-h shortcut
    pub fn enter(&self, resuming: bool, for_replace: bool) {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        imp.context.replace(Some(sourceview5::SearchContext::new(
            &buffer,
            Some(&self.imp().settings),
        )));

        let insert_iter = buffer.iter_at_mark(&buffer.get_insert());
        imp.offset_when_entered.set(insert_iter.offset());
        self.setup_current_match_styling();
        if for_replace {
            imp.revealer.set_reveal_child(true);
        }

        // Ensure when restarting search any term remains selected so it can be easily replaced by
        // typing.
        imp.restarting_with_nonempty_term
            .set(!resuming && imp.search_entry.get_text() != "");

        imp.search_entry.prepare_entry_reentering(resuming);

        let context_opt = imp.context.borrow();
        let context = context_opt.as_ref().unwrap();
        let handler_id = context.connect_notify_local(
            Some("occurrences-count"),
            clone!(
                #[weak(rename_to = bar)]
                self,
                move |_, _| bar.update_state_on_match_count_change()
            ),
        );
        imp.context_signal_handler_id.replace(Some(handler_id));

        let handler_id = buffer.connect_notify_local(
            Some("cursor-moved"),
            clone!(
                #[weak(rename_to = bar)]
                self,
                move |_, _| bar.on_cursor_moved()
            ),
        );
        imp.cursor_signal_handler_id.replace(Some(handler_id));

        self.set_can_replace(false);
        self.set_active(true);
    }

    /// Exit search
    pub fn exit(&self) {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        buffer.disconnect(imp.cursor_signal_handler_id.take().unwrap());
        if let Some(context) = imp.context.borrow().as_ref() {
            context.disconnect(imp.context_signal_handler_id.take().unwrap());
        }
        imp.context.replace(None);
        let (start, end) = buffer.bounds();
        if let Some(tag) = imp.current_match_tag.borrow().as_ref() {
            buffer.remove_tag(tag, &start, &end);
        }
        imp.current_match_tag.replace(None);
        imp.revealer.set_reveal_child(false);
        self.set_active(false);
    }

    /// Disable actions
    pub fn disable_actions(&self) {
        self.action_set_enabled("editor-search.forward", false);
        self.action_set_enabled("editor-search.backward", false);
    }

    /// Move to next search match after `from_iter`, the current match or the cursor
    pub fn move_forward(&self, from_iter: Option<gtk::TextIter>) {
        let imp = self.imp();
        if imp.context.borrow().is_none() {
            if imp.search_entry.get_text() != "" {
                self.emit_by_name::<()>("resumed", &[]);
            } else {
                return;
            }
        }
        let start_iter: Option<gtk::TextIter>;
        if let Some(iter) = from_iter {
            start_iter = Some(iter);
        } else {
            let buffer = imp.sourceview.get().unwrap().buffer();
            if buffer.has_selection() {
                let Some((mut start, mut end)) = buffer.selection_bounds() else {
                    return;
                };
                start.order(&mut end);
                start_iter = Some(end);
            } else {
                let mark = buffer.get_insert();
                start_iter = Some(buffer.iter_at_mark(&mark));
            }
        }
        if let Some(context) = imp.context.borrow().as_ref() {
            if let Some(from_iter) = start_iter {
                if let Some((match_start, match_end, _)) = context.forward(&from_iter) {
                    self.on_context_forward(match_start, match_end);
                } else {
                    self.set_can_replace(false);
                }
                if imp.restarting_with_nonempty_term.get() {
                    imp.restarting_with_nonempty_term.replace(false);
                }
            }
        }
    }

    // Move to previous search match before the current match or the cursor
    pub fn move_backward(&self) {
        let imp = self.imp();
        if imp.context.borrow().is_none() {
            if imp.search_entry.get_text() != "" {
                self.emit_by_name::<()>("resumed", &[]);
            } else {
                return;
            }
        }

        let buffer = imp.sourceview.get().unwrap().buffer();
        let start_iter = if buffer.has_selection() {
            let Some((mut start, mut end)) = buffer.selection_bounds() else {
                return;
            };
            start.order(&mut end);
            Some(start)
        } else {
            let mark = buffer.get_insert();
            Some(buffer.iter_at_mark(&mark))
        };

        if let Some(context) = imp.context.borrow().as_ref() {
            if let Some(from_iter) = start_iter {
                if let Some((match_start, match_end, _)) = context.backward(&from_iter) {
                    self.on_context_backward(match_start, match_end);
                } else {
                    self.set_can_replace(false);
                }
            }
        }
    }

    /// Toggle visibility of the replace entry
    pub fn toggle_replace_visible(&self) {
        let imp = self.imp();
        if !self.active() {
            self.emit_by_name::<()>("open-for-replace", &[]);
            return;
        }
        let reveal = !imp.revealer.reveals_child();
        imp.revealer.set_reveal_child(reveal);
        if reveal {
            // Clearing the replace entry here to avoid the current match selection in the buffer
            // being removed, which would result in replace not working until the match is
            // re-navigated to. Ideally selection wouldn't be used to identify the current search
            // match
            imp.replace_entry.set_text("");
            imp.replace_entry.grab_focus();
            self.set_can_replace(self.have_search_term_selection());
        }
    }

    /// Replace the selection with the text in the search entry
    pub fn replace_selection(&self) {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        if !self.have_search_term_selection() {
            return;
        }
        let Some((mut start, mut end)) = buffer.selection_bounds() else {
            return;
        };
        imp.avoid_jumping_during_replace.replace(true);
        buffer.delete(&mut start, &mut end);
        let new_text = imp.replace_entry.text();
        if !new_text.is_empty() {
            buffer.insert(&mut start, new_text.as_str());
        }
        self.move_forward(None);
    }

    fn setup_current_match_styling(&self) {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        let table = buffer.tag_table();

        if let Some(tag) = imp.current_match_tag.borrow().as_ref() {
            table.remove(tag);
        }

        if let Some(tag) = buffer.create_tag(None, &[]) {
            if let Some(scheme) = buffer.style_scheme() {
                if let Some(style) = scheme.style("current-search-match") {
                    style.apply(&tag);
                }
            }
            tag.set_priority(table.size() - 1);
            imp.current_match_tag.replace(Some(tag));
        } else {
            imp.current_match_tag.replace(None);
        }
    }

    fn have_search_term_selection(&self) -> bool {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        if !buffer.has_selection() {
            return false;
        }
        let Some((start, end)) = buffer.selection_bounds() else {
            return false;
        };
        start.text(&end).to_lowercase() == imp.search_entry.get_text().to_lowercase()
    }

    fn jump_to_first(&self) {
        let imp = self.imp();
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();
        let start_iter = buffer.iter_at_offset(imp.offset_when_entered.get());
        self.move_forward(Some(start_iter));
    }

    fn update_state_on_match_count_change(&self) {
        let imp = self.imp();
        if let Some(context) = imp.context.borrow().as_ref() {
            let count = context.occurrences_count();
            imp.search_entry.set_occurrence_count(count);
            imp.search_entry.set_occurrence_position(0);

            let search_can_move = count > 0;
            if !imp.sourceview.get().unwrap().has_focus() {
                if search_can_move && !imp.avoid_jumping_during_replace.get() {
                    self.jump_to_first();
                } else if imp.restarting_with_nonempty_term.get() {
                    imp.restarting_with_nonempty_term.replace(false);
                }
            }

            self.action_set_enabled("editor-search.forward", search_can_move);
            self.action_set_enabled("editor-search.backward", search_can_move);
            imp.avoid_jumping_during_replace.replace(false);
        }
    }

    fn on_cursor_moved(&self) {
        self.update_tagging_and_occurrence_position(None, None);
        self.set_can_replace(false);
    }

    fn on_search_text_changed(&self) {
        let imp = self.imp();
        self.set_can_replace(false);
        imp.search_entry.set_occurrence_count(0);
        imp.search_entry.set_occurrence_position(0);
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();

        // Clear any tagged matches when deleting the search term
        let (start, end) = buffer.bounds();
        if let Some(tag) = imp.current_match_tag.borrow().as_ref() {
            buffer.remove_tag(tag, &start, &end);
        }
    }

    fn update_tagging_and_occurrence_position(
        &self,
        match_start: Option<gtk::TextIter>,
        match_end: Option<gtk::TextIter>,
    ) {
        let imp = self.imp();
        self.update_current_tag_priority();
        if let Some(context) = imp.context.borrow().as_ref() {
            if imp.current_match_tag.borrow().is_none() {
                return;
            }
            let buffer = imp
                .sourceview
                .get()
                .unwrap()
                .buffer()
                .downcast::<sourceview5::Buffer>()
                .unwrap();

            let mut new_position = 0;

            if buffer.has_selection() {
                if let Some((mut start, mut end)) = buffer.selection_bounds() {
                    start.order(&mut end);
                    new_position = context.occurrence_position(&start, &end);
                };
            }
            imp.search_entry.set_occurrence_position(new_position);

            let tag_binding = imp.current_match_tag.borrow();
            let tag = tag_binding.as_ref().unwrap();
            let (start, end) = buffer.bounds();
            buffer.remove_tag(tag, &start, &end);

            if let (Some(match_start), Some(match_end)) = (match_start, match_end) {
                buffer.apply_tag(tag, &match_start, &match_end);
                self.update_current_tag_priority();
            }
        }
    }

    fn on_context_forward(&self, match_start: gtk::TextIter, match_end: gtk::TextIter) {
        let imp = self.imp();
        if imp.current_match_tag.borrow().is_none() {
            log::error!("Failed to move to next match");
            return;
        }
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();

        if imp.restarting_with_nonempty_term.get() {
            buffer.place_cursor(&match_start);
        } else {
            buffer.select_range(&match_start, &match_end);
            self.update_tagging_and_occurrence_position(Some(match_start), Some(match_end));
        }
        imp.sourceview.get().unwrap().jump_to_insertion_point();
        self.set_can_replace(true);
    }

    fn on_context_backward(&self, match_start: gtk::TextIter, match_end: gtk::TextIter) {
        let imp = self.imp();
        if imp.current_match_tag.borrow().is_none() {
            return;
        }
        let buffer = imp
            .sourceview
            .get()
            .unwrap()
            .buffer()
            .downcast::<sourceview5::Buffer>()
            .unwrap();

        log::info!("select_range");
        buffer.select_range(&match_start, &match_end);
        self.update_tagging_and_occurrence_position(Some(match_start), Some(match_end));
        imp.sourceview.get().unwrap().jump_to_insertion_point();
        self.set_can_replace(true);
    }

    fn update_current_tag_priority(&self) {
        let imp = self.imp();
        if let Some(tag) = imp.current_match_tag.borrow().as_ref() {
            let buffer = imp
                .sourceview
                .get()
                .unwrap()
                .buffer()
                .downcast::<sourceview5::Buffer>()
                .unwrap();

            tag.set_priority(buffer.tag_table().size() - 1);
        }
    }
}
