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

use crate::{FullyQualifiedName, PostgresPlugin, node};

#[derive(Debug)]
pub struct ColumnNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) fqn: FullyQualifiedName,
}

impl ColumnNodeData {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        fqn: FullyQualifiedName,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            fqn: fqn,
        };
    }
}

impl NodeData for ColumnNodeData {
    fn kind(&self) -> NodeKind {
        return NodeKind::Column;
    }

    fn name(&self) -> String {
        let name = match self.fqn.clone().column {
            None => String::from("unknown"),
            Some(name) => name,
        };
        return name.clone();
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
