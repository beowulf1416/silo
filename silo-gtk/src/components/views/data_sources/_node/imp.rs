use gtk::{gio, glib, prelude::*, subclass::prelude::*};
use std::cell::RefCell;
use std::sync::Arc;
use tracing::{debug, info};

use silo_api::{Plugin, node::NodeData};

#[derive(Debug)]
pub struct NodeImpl {
    pub(super) plugin: RefCell<Option<Arc<dyn Plugin>>>,
    pub(super) data: RefCell<Option<Arc<dyn NodeData>>>,
    pub(super) store: gio::ListStore,
}

impl NodeImpl {
    pub fn get_child_nodes(&self) -> gio::ListStore {
        info!("NodeImpl::get_child_nodes()");

        let plugin = self.plugin.borrow().clone().expect("Plugin expected");
        let data = self.data.borrow().clone().expect("NodeData expected");

        // if let Ok(result) = plugin.get_child_nodes(data) {
        //     if let Some(nodes) = result {
        //         self.store.remove_all();
        //         nodes.iter().for_each(|n| {
        //             self.store
        //                 .append(&super::Node::new(plugin.clone(), n.clone()));
        //         });
        //     }
        // }

        if let Err(e) = plugin.populate_child_nodes(data, self.store) {
            error!("NodeImpl::get_child_nodes() error {:?}", e);
        }

        return self.store.clone();
    }
}

impl ObjectImpl for NodeImpl {}

#[glib::object_subclass]
impl ObjectSubclass for NodeImpl {
    const NAME: &'static str = "NodeImpl";
    type Type = super::Node;
    type ParentType = glib::Object;
}

impl Default for NodeImpl {
    fn default() -> Self {
        return Self {
            plugin: RefCell::new(None),
            data: RefCell::new(None),
            store: gio::ListStore::new::<super::Node>(),
        };
    }
}
