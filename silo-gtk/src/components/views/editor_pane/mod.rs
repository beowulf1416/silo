mod imp;

use gtk::{glib, prelude::*, subclass::prelude::*};
use tracing::info;

glib::wrapper! {
    pub struct EditorPane(ObjectSubclass<imp::EditorPaneImpl>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget
    ;
}

impl EditorPane {
    pub fn new() -> Self {
        info!("EditorPane::new()");

        let view: Self = glib::Object::builder()
            // .property("application", app)
            .build();
        return view;
    }

    pub fn add_editor(&self, label: &str, editor: gtk::Widget) {
        info!("EditorPane::add_editor()");

        let imp = self.imp();
        imp.add_editor(&label, editor);
    }
}

impl Default for EditorPane {
    fn default() -> Self {
        info!("EditorPane::default()");

        return EditorPane::new();
    }
}
