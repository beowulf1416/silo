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

const SQL_FETCH_SCHEMAS: &str = "select schema_name from information_schema.schemata";

#[derive(Debug, FromRow, Serialize)]
struct Schema {
    pub schema_name: String,
}

#[derive(Debug)]
pub struct SchemaNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) name: String,
}

impl SchemaNodeData {
    pub fn new(plugin: Arc<PostgresPlugin>, parent: Arc<dyn NodeData>, name: String) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            name: name,
        };
    }
}

impl NodeData for SchemaNodeData {
    fn kind(&self) -> NodeKind {
        return NodeKind::Schema;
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

pub struct SchemaNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
}

impl SchemaNodeDataHelper {
    pub fn new(plugin: Arc<PostgresPlugin>, parent: Arc<dyn NodeData>) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
        };
    }

    pub fn populate_schema_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("SchemaNodeDataHelper::populate_schema_nodes()");

        let store_clone = store.clone();
        let plugin = self.plugin.clone();
        let dsn = self.parent.dsn();
        let parent = self.parent.clone();

        let pool = match plugin.pool.get(&dsn) {
            None => {
                error!("populate_schema_nodes() data source {} not found", dsn);
                return Err(SiloError::DataSourceError);
            }
            Some(pool) => pool.clone(),
        };

        glib::MainContext::default().spawn_local(async move {
            let runtime = get_runtime();
            match runtime
                .spawn(async move {
                    return match sqlx::query_as::<_, Schema>(SQL_FETCH_SCHEMAS)
                        .fetch_all(&pool)
                        .await
                    {
                        Err(e) => {
                            error!("error {:?}", e);
                            Err(SiloError::DataSourceError)
                        }
                        Ok(schemas) => Ok(schemas),
                    };
                })
                .await
            {
                Err(_) => {
                    error!("populate_schema_nodes() join error");
                    // return Err(SiloError::DataSourceError);
                }
                Ok(Err(e)) => {
                    error!("populate_schema_nodes() error {:?}", e);
                    // return Err(SiloError::DataSourceError);
                }
                Ok(Ok(schemas)) => {
                    store_clone.remove_all();
                    schemas.iter().for_each(|s| {
                        let node_data: Arc<dyn NodeData> = Arc::new(SchemaNodeData::new(
                            plugin.clone(),
                            parent.clone(),
                            s.schema_name.clone(),
                        ));
                        let node = Node::new(node_data);
                        store_clone.append(&node);
                    });
                }
            }
        });

        store.remove_all();

        return Ok(());
    }

    pub fn populate_schema_object_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("SchemaNodeDataHelper::populate_schema_object_nodes()");

        if let Some(schema_node) = self.parent.get_parent_node() {
            debug!("schema_node {}", schema_node.name());
        }

        let schema_name = match self.parent.get_parent_node() {
            None => String::from(""),
            Some(node) => node.name(),
        };

        store.remove_all();

        let node_data: Arc<dyn NodeData> =
            Arc::new(node::schema_tables_node::SchemaTablesNodeData::new(
                self.plugin.clone(),
                self.parent.clone(),
                schema_name,
            ));
        let node = Node::new(node_data);
        store.append(&node);

        let node_data: Arc<dyn NodeData> =
            Arc::new(node::schema_views_node::SchemaViewsNodeData::new(
                self.plugin.clone(),
                self.parent.clone(),
            ));
        let node = Node::new(node_data);
        store.append(&node);

        return Ok(());
    }
}
