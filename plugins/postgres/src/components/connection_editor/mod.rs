mod imp;

use gtk::{glib, prelude::*, subclass::prelude::*};
use silo_api::SiloMessages;
use tokio::sync::mpsc::Sender;
use tracing::info;

use crate::PostgresPlugin;

glib::wrapper! {
    pub struct ConnectionEditor(ObjectSubclass<imp::ConnectionEditorImpl>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget
    ;
}

impl ConnectionEditor {
    pub fn new(sender: Sender<SiloMessages>) -> Self {
        info!("ConnectionEditor::new()");

        let view: Self = glib::Object::builder()
            // .property("application", app)
            .build();

        let imp = view.imp();
        imp.sender.replace(Some(sender));

        return view;
    }

    pub fn set_plugin(&self, plugin: PostgresPlugin) {
        info!("ConnectionEditor::set_plugin()");

        let imp = self.imp();
        imp.plugin.replace(Some(plugin));
    }
}
