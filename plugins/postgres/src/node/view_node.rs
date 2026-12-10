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

use crate::{
    FullyQualifiedName, PostgresPlugin,
    node::{self, column_node},
};

const SQL_FETCH_COLUMNS: &str = "select \
    column_name, \
    data_type, \
    ordinal_position \
from information_schema.columns \
where table_schema = $1 \
  AND table_name = $2";

#[derive(Debug, FromRow, Serialize)]
struct Column {
    pub column_name: String,
    pub data_type: String,
    pub ordinal_position: String,
}

#[derive(Debug)]
pub struct ViewNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) name: String,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl ViewNodeData {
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

impl NodeData for ViewNodeData {
    fn kind(&self) -> NodeKind {
        let fqn = self.fqn.clone();

        let schema = match fqn.schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };

        let view = match fqn.view {
            None => String::from("unknown"),
            Some(view) => view,
        };

        return NodeKind::View {
            schema: schema,
            view: view,
        };
    }

    fn name(&self) -> String {
        // return self.name.clone();
        return match self.fqn.clone().view {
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

pub struct ViewNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) fqn: FullyQualifiedName,
}

impl ViewNodeDataHelper {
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

    pub fn populate_column_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("ViewNodeDataHelper::populate_column_nodes()");

        let store_clone = store.clone();
        let dsn = self.parent.dsn();
        let plugin = self.plugin.clone();
        let parent = self.parent.clone();

        let fqn = self.fqn.clone();
        let schema = match fqn.clone().schema {
            None => String::from(""),
            Some(schema) => schema,
        };

        let view = match fqn.clone().view {
            None => String::from("unknown"),
            Some(view) => view,
        };

        debug!("schema {} view {}", schema, view);

        let pool = match plugin.pool.get(&dsn) {
            None => {
                error!(
                    "ViewNodeDataHelper::populate_column_nodes() data source {} not found",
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
                        .bind(schema.clone())
                        .bind(view.clone())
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
                    error!("ViewNodeDataHelper::populate_column_nodes() error {:?}", e);
                }
                Ok(Err(e)) => {
                    error!("ViewNodeDataHelper::populate_column_nodes() error {:?}", e);
                }
                Ok(Ok(tables)) => {
                    // debug!("tables {:?}", tables);

                    store_clone.remove_all();
                    tables.iter().for_each(|c| {
                        let node_data: Arc<dyn NodeData> =
                            Arc::new(column_node::ColumnNodeData::new(
                                plugin.clone(),
                                parent.clone(),
                                fqn.clone(),
                            ));
                        let node = Node::new(node_data);
                        store_clone.append(&node);
                    });
                }
            }
        });

        return Ok(());
    }
}
