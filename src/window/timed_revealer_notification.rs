// SPDX-FileCopyrightText: 2025  Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::subclass::prelude::BinImpl;
use gtk::{glib, glib::clone, subclass::prelude::*};

mod imp {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/org/gnome/gitlab/cheywood/Buffer/ui/timed_revealer_notification.ui")]
    pub struct TimedRevealerNotification {
        #[template_child]
        pub revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub label: TemplateChild<gtk::Label>,
        pub timeout_source_id: RefCell<Option<glib::SourceId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TimedRevealerNotification {
        const NAME: &'static str = "TimedRevealerNotification";
        type Type = super::TimedRevealerNotification;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for TimedRevealerNotification {}
    impl WidgetImpl for TimedRevealerNotification {}
    impl BinImpl for TimedRevealerNotification {}
}

glib::wrapper! {
    pub struct TimedRevealerNotification(ObjectSubclass<imp::TimedRevealerNotification>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for TimedRevealerNotification {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl TimedRevealerNotification {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Show `label_text` in a notification for `duration` seconds
    pub fn show(&self, label_text: &str, duration: f32) {
        let imp = self.imp();
        imp.label.set_text(label_text);
        if let Some(source_id) = imp.timeout_source_id.take() {
            source_id.remove();
        }

        let duration_ms = duration * 1000.0 + imp.revealer.transition_duration() as f32;
        let source_id = glib::timeout_add_local_once(
            std::time::Duration::from_millis(duration_ms as u64),
            clone!(
                #[weak(rename_to = this)]
                self,
                move || this.hide()
            ),
        );
        imp.timeout_source_id.replace(Some(source_id));

        imp.revealer.set_reveal_child(true);
    }

    fn hide(&self) {
        let imp = self.imp();
        imp.timeout_source_id.replace(None);
        imp.revealer.set_reveal_child(false);
    }
}
