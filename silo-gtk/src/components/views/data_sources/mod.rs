mod imp;
// mod node;

use gtk::{glib, prelude::*, subclass::prelude::*};
use tracing::info;

use silo_api::node::DataSource;

glib::wrapper! {
    pub struct DataSources(ObjectSubclass<imp::DataSourcesImpl>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget
    ;
}

impl DataSources {
    pub fn new() -> Self {
        info!("DataSources::new()");

        let view: Self = glib::Object::builder()
            // .property("application", app)
            .build();
        return view;
    }

    pub fn data_source_add(&self, ds: DataSource) {
        info!("DataSources::data_source_add()");

        let imp = self.imp();
        imp.data_source_add(ds);
    }
}

impl Default for DataSources {
    fn default() -> Self {
        return DataSources::new();
    }
}
