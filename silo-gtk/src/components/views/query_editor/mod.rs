mod imp;

use gtk::{glib, prelude::*, subclass::prelude::*};
use tracing::info;

glib::wrapper! {
    pub struct QueryEditor(ObjectSubclass<imp::QueryEditorImpl>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget
    ;
}

impl QueryEditor {
    pub fn new() -> Self {
        info!("EditorPane::new()");

        let view: Self = glib::Object::builder()
            // .property("application", app)
            .build();
        return view;
    }
}
