use gtk::{gio, glib};
use serde::Serialize;
use sqlx::prelude::FromRow;
use std::sync::Arc;
use tracing::{debug, error, info};

use silo_api::{
    Plugin,
    node::{NodeData, NodeKind},
};

use crate::PostgresPlugin;

const NAME: &str = "Views";

#[derive(Debug)]
pub struct SchemaViewsNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
}

impl SchemaViewsNodeData {
    pub fn new(plugin: Arc<PostgresPlugin>, parent: Arc<dyn NodeData>) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
        };
    }
}

impl NodeData for SchemaViewsNodeData {
    fn kind(&self) -> NodeKind {
        return NodeKind::SchemaViews;
    }

    fn name(&self) -> String {
        return String::from(NAME);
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
