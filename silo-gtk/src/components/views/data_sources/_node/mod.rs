mod imp;

use gtk::{gio, glib, prelude::*, subclass::prelude::*};
use std::sync::Arc;
use tracing::info;

use silo_api::{Plugin, node::NodeData};

glib::wrapper! {
    pub struct Node(ObjectSubclass<imp::NodeImpl>);
}

impl Node {
    pub fn new(plugin: Arc<dyn Plugin>, data: Arc<dyn NodeData>) -> Self {
        let obj: Self = glib::Object::builder().build();

        let imp = obj.imp();
        imp.plugin.replace(Some(plugin));
        imp.data.replace(Some(data));

        return obj;
    }

    pub fn name(&self) -> String {
        let imp = self.imp();
        let data = imp
            .data
            .borrow()
            .clone()
            .expect("DataSourceNodeData expected");
        return data.name();
    }

    pub fn get_child_nodes(&self) -> gio::ListStore {
        info!("Node::get_child_nodes()");

        let imp = self.imp();
        return imp.get_child_nodes();
    }
}
