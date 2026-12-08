use gtk::{gio, glib};
use serde::Serialize;
use sqlx::prelude::FromRow;
use std::sync::Arc;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError,
    components::node::Node,
    get_runtime,
    node::{NodeData, NodeKind},
};

use crate::{PostgresPlugin, node};

#[derive(Debug)]
pub struct TableNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) name: String,
    pub(super) schema_name: String,
}

impl TableNodeData {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        name: String,
        schema_name: String,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            name: name,
            schema_name: schema_name,
        };
    }
}

impl NodeData for TableNodeData {
    fn kind(&self) -> NodeKind {
        return NodeKind::Table;
    }

    fn name(&self) -> String {
        return self.name.clone();
    }

    fn dsn(&self) -> String {
        return self.parent.dsn();
    }

    fn get_plugin(&self) -> Arc<dyn Plugin> {
        return self.plugin.clone();
    }

    fn get_parent_node(&self) -> Option<Arc<dyn NodeData>> {
        return Some(self.parent.clone());
    }
}
