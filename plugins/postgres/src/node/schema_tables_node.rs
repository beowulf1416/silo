use gtk::{gio, glib};
use serde::Serialize;
use sqlx::{Arguments, prelude::FromRow};
use std::sync::Arc;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError,
    components::*,
    get_runtime,
    node::{NodeData, NodeKind},
};

use crate::{PostgresPlugin, node::*};

const TABLES: &str = "Tables";
const SQL_FETCH_TABLES: &str = "select \
    table_name \
from information_schema.tables \
where \
  table_type = 'BASE TABLE' \
  and table_schema = $1";

#[derive(Debug, FromRow, Serialize)]
struct Table {
    pub table_name: String,
}

#[derive(Debug)]
pub struct SchemaTablesNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl SchemaTablesNodeData {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        // schema_name: String,
        fqn: FullyQualifiedName,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            // schema_name: schema_name,
            fqn: fqn,
        };
    }
}

impl NodeData for SchemaTablesNodeData {
    fn kind(&self) -> NodeKind {
        let schema = match self.fqn.clone().schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };
        return NodeKind::SchemaTables(schema);
    }

    fn name(&self) -> String {
        return String::from(TABLES);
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

pub struct SchemaTablesNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl SchemaTablesNodeDataHelper {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        // schema_name: String,
        fqn: FullyQualifiedName,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            // schema_name: schema_name,
            fqn: fqn,
        };
    }

    pub fn populate_table_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("SchemaTablesNodeDataHelper::populate_table_nodes()");

        let store_clone = store.clone();
        let plugin = self.plugin.clone();
        let dsn = self.parent.dsn();
        let parent = self.parent.clone();
        let fqn = self.fqn.clone();

        // let schema_name = self.schema_name.clone();
        // let schema_name_clone = schema_name.clone();

        let schema_name = match fqn.clone().schema {
            None => String::from(""),
            Some(name) => name,
        };
        // let schema_name_clone = schema_name.clone();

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
                    return match sqlx::query_as::<_, Table>(SQL_FETCH_TABLES)
                        .bind(schema_name.clone())
                        .fetch_all(&pool)
                        .await
                    {
                        Err(e) => {
                            error!("error {:?}", e);
                            Err(SiloError::DataSourceError)
                        }
                        Ok(tables) => Ok(tables),
                    };
                })
                .await
            {
                Err(e) => {
                    error!(
                        "SchemaTablesNodeDataHelper::populate_table_nodes() error {:?}",
                        e
                    );
                }
                Ok(Err(e)) => {
                    error!(
                        "SchemaTablesNodeDataHelper::populate_table_nodes() error {:?}",
                        e
                    );
                }
                Ok(Ok(tables)) => {
                    // debug!("tables {:?}", tables);

                    store_clone.remove_all();
                    tables.iter().for_each(|t| {
                        let mut fqn_mut = fqn.clone();
                        fqn_mut.table = Some(t.table_name.clone());

                        let node_data: Arc<dyn NodeData> =
                            Arc::new(table_node::TableNodeData::new(
                                plugin.clone(),
                                parent.clone(),
                                // t.table_name.clone(),
                                // schema_name_clone.clone(),
                                fqn_mut,
                            ));
                        let node = node::Node::new(node_data);
                        store_clone.append(&node);
                    });
                }
            }
        });

        store.remove_all();

        return Ok(());
    }
}
