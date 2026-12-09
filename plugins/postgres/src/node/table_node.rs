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
pub struct TableNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) name: String,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl TableNodeData {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        // name: String,
        // schema_name: String,
        fqn: FullyQualifiedName,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            // name: name,
            // schema_name: schema_name,
            fqn: fqn,
        };
    }
}

impl NodeData for TableNodeData {
    fn kind(&self) -> NodeKind {
        let fqn = self.fqn.clone();

        let schema = match fqn.schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };

        let table = match fqn.table {
            None => String::from("unknown"),
            Some(table) => table,
        };
        return NodeKind::Table(schema, table);
    }

    fn name(&self) -> String {
        // return self.name.clone();
        return match self.fqn.clone().table {
            None => String::from("unknown"),
            Some(name) => name,
        };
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

pub struct TableNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) fqn: FullyQualifiedName,
}

impl TableNodeDataHelper {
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

    pub fn populate_table_object_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("TableNodeDataHelper::populate_table_object_nodes()");

        let fqn = self.fqn.clone();

        store.remove_all();

        let node_data: Arc<dyn NodeData> =
            Arc::new(node::table_columns_node::TableColumnsNodeData::new(
                self.plugin.clone(),
                self.parent.clone(),
                // schema_name.clone(),
                fqn.clone(),
            ));
        let node = Node::new(node_data);
        store.append(&node);

        let node_data: Arc<dyn NodeData> =
            Arc::new(node::table_indexes_node::TableIndexesNodeData::new(
                self.plugin.clone(),
                self.parent.clone(),
                // schema_name.clone(),
                fqn.clone(),
            ));
        let node = Node::new(node_data);
        store.append(&node);

        return Ok(());
    }
}
