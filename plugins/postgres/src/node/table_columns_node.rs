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

const NAME: &str = "Columns";
const SQL_FETCH_COLUMNS: &str = "select \
    column_name, \
    data_type, \
    column_default, \
    is_nullable \
from information_schema.columns \
where \
  table_schema = $1 \
  and table_name = $2";

#[derive(Debug, FromRow, Serialize)]
struct Column {
    pub column_name: String,
    pub data_type: String,
    pub column_default: Option<String>,
    pub is_nullable: Option<String>,
}

#[derive(Debug)]
pub struct TableColumnsNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    // pub(super) table_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl TableColumnsNodeData {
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

impl NodeData for TableColumnsNodeData {
    fn kind(&self) -> NodeKind {
        let schema = match self.fqn.clone().schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };

        let table = match self.fqn.clone().table {
            None => String::from("unknown"),
            Some(table) => table,
        };

        // let column = match self.fqn.clone().column {
        //     None => String::from("unknown"),
        //     Some(name) => name,
        // };

        return NodeKind::TableColumns(schema, table);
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

pub struct TableColumnsNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    // pub(super) table_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl TableColumnsNodeDataHelper {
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

    pub fn populate_table_column_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("TableColumnsNodeDataHelper::populate_table_column_nodes()");

        let store_clone = store.clone();
        let plugin = self.plugin.clone();
        let dsn = self.parent.dsn();
        let parent = self.parent.clone();

        let fqn = self.fqn.clone();
        let schema_name = match fqn.clone().schema {
            None => String::from(""),
            Some(schema) => schema,
        };
        let table_name = match fqn.clone().table {
            None => String::from(""),
            Some(name) => name,
        };

        let pool = match plugin.pool.get(&dsn) {
            None => {
                error!(
                    "TableColumnsNodeDataHelper::populate_table_column_nodes() data source {} not found",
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
                    return match sqlx::query_as::<_, Column>(SQL_FETCH_COLUMNS)
                        .bind(schema_name.clone())
                        .bind(table_name.clone())
                        .fetch_all(&pool)
                        .await
                    {
                        Err(e) => {
                            error!("error {:?}", e);
                            Err(SiloError::DataSourceError)
                        }
                        Ok(columns) => Ok(columns),
                    };
                })
                .await
            {
                Err(e) => {
                    error!(
                        "TableColumnsNodeDataHelper::populate_table_column_nodes() error {:?}",
                        e
                    );
                }
                Ok(Err(e)) => {
                    error!(
                        "TableColumnsNodeDataHelper::populate_table_column_nodes() error {:?}",
                        e
                    );
                }
                Ok(Ok(columns)) => {
                    // debug!("tables {:?}", columns);

                    store_clone.remove_all();
                    columns.iter().for_each(|c| {
                        // let mut fqn_mut = fqn.clone();
                        // fqn_mut.column = Some(c.column_name.clone());
                        let node_data: Arc<dyn NodeData> =
                            Arc::new(column_node::ColumnNodeData::new(
                                plugin.clone(),
                                parent.clone(),
                                // fqn_mut,
                                FullyQualifiedNameBuilder::from(&fqn)
                                    .column(c.column_name.clone())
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
