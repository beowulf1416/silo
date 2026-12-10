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

const NAME: &str = "Indexes";
const SQL_FETCH_INDEXES: &str = "select \
    indexname, \
    indexdef \
from pg_indexes \
where tablename = $1";

#[derive(Debug, FromRow, Serialize)]
struct TableIndex {
    pub indexname: String,
    pub indexdef: String,
}

#[derive(Debug)]
pub struct TableIndexesNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    // pub(super) table_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl TableIndexesNodeData {
    pub fn new(
        plugin: Arc<PostgresPlugin>,
        parent: Arc<dyn NodeData>,
        // schema_name: String,
        // table_name: String,
        fqn: FullyQualifiedName,
    ) -> Self {
        return Self {
            plugin: plugin,
            parent: parent,
            // schema_name: schema_name,
            // table_name: table_name,
            fqn: fqn,
        };
    }
}

impl NodeData for TableIndexesNodeData {
    fn kind(&self) -> NodeKind {
        let schema = match self.fqn.clone().schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };

        let table = match self.fqn.clone().table {
            None => String::from("unknown"),
            Some(table) => table,
        };

        return NodeKind::TableIndexes(schema, table);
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

pub struct TableIndexesNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    // pub(super) table_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl TableIndexesNodeDataHelper {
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

    pub fn populate_table_index_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("TableIndexesNodeDataHelper::populate_table_index_nodes()");

        let store_clone = store.clone();
        let plugin = self.plugin.clone();
        let dsn = self.parent.dsn();
        let parent = self.parent.clone();

        let fqn = self.fqn.clone();
        let schema_name = match fqn.clone().schema {
            None => String::from(""),
            Some(name) => name,
        };

        let table_name = match fqn.clone().table {
            None => String::from(""),
            Some(name) => name,
        };

        let pool = match plugin.pool.get(&dsn) {
            None => {
                error!(
                    "TableIndexesNodeDataHelper::populate_table_index_nodes() data source {} not found",
                    dsn
                );
                return Err(SiloError::DataSourceError);
            }
            Some(pool) => pool.clone(),
        };

        glib::MainContext::default().spawn_local(async move {
            let runtime = get_runtime();
            match runtime
                .spawn(async move {
                    return match sqlx::query_as::<_, TableIndex>(SQL_FETCH_INDEXES)
                        .bind(schema_name)
                        .bind(table_name)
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
                        "TableIndexesNodeDataHelper::populate_table_index_nodes() error {:?}",
                        e
                    );
                }
                Ok(Err(e)) => {
                    error!(
                        "TableIndexesNodeDataHelper::populate_table_index_nodes() error {:?}",
                        e
                    );
                }
                Ok(Ok(indexes)) => {
                    // debug!("indexes {:?}", indexes);

                    store_clone.remove_all();
                    indexes.iter().for_each(|i| {
                        // let mut fqn_mut = fqn.clone();
                        // fqn_mut.index = Some(i.indexname.clone());

                        let node_data: Arc<dyn NodeData> =
                            Arc::new(index_node::IndexNodeData::new(
                                plugin.clone(),
                                parent.clone(),
                                FullyQualifiedNameBuilder::from(&fqn)
                                    .index(i.indexname.clone())
                                    .build(),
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
