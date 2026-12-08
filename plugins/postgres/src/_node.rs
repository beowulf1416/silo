use gtk::{gio, glib, prelude::*, subclass::prelude::*};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use std::sync::Arc;
use tokio::task::JoinError;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError,
    components::node::Node,
    get_runtime,
    node::{NodeData, NodeKind},
};

use crate::PostgresPlugin;

const SQL_FETCH_SCHEMAS: &str = "select schema_name from information_schema.schemata";

#[derive(Debug)]
pub struct SchemaNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) dsn: String,
    pub(super) name: String,
}

impl SchemaNodeData {}

impl NodeData for SchemaNodeData {
    fn kind(&self) -> NodeKind {
        return NodeKind::Schema;
    }

    fn name(&self) -> String {
        return self.name.clone();
    }

    fn dsn(&self) -> String {
        return self.dsn.clone();
    }

    //     fn set_plugin(&self, plugin: Arc<dyn Plugin>) {
    //         // do nothing
    //     }

    fn get_plugin(&self) -> Arc<dyn Plugin> {
        return self.plugin.clone();
    }
}

#[derive(Debug, FromRow, Serialize)]
struct Schema {
    pub schema_name: String,
}

pub(super) fn populate_schema_nodes(
    plugin: &PostgresPlugin,
    node: Arc<dyn NodeData>,
    store: gio::ListStore,
) -> Result<(), SiloError> {
    info!("populate_schema_nodes()");

    let store_clone = store.clone();
    let plugin_clone = plugin.clone();
    let dsn = node.dsn();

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
                    let node_data: Arc<dyn NodeData> = Arc::new(SchemaNodeData {
                        plugin: Arc::new(plugin_clone.clone()),
                        dsn: dsn.clone(),
                        name: s.schema_name.clone(),
                    });
                    let node = Node::new(node_data);
                    store_clone.append(&node);
                });
            }
        }
    });

    store.remove_all();

    return Ok(());
}

pub fn populate_schema_object_nodes(
    plugin: &PostgresPlugin,
    node: Arc<dyn NodeData>,
    store: gio::ListStore,
) -> Result<(), SiloError> {
    info!("populate_schema_object_nodes()");

    let store_clone = store.clone();
    let plugin_clone = plugin.clone();
    let dsn = node.dsn();

    let pool = match plugin.pool.get(&dsn) {
        None => {
            error!(
                "populate_schema_object_nodes() data source {} not found",
                dsn
            );
            return Err(SiloError::DataSourceError);
        }
        Some(pool) => pool.clone(),
    };

    store.remove_all();

    let nd: Arc<dyn NodeData> = Arc::new();

    return Ok(());
}
