use gtk::{gio, glib};
use serde::Serialize;
use sqlx::prelude::FromRow;
use std::sync::Arc;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError,
    components::*,
    get_runtime,
    node::{NodeData, NodeKind},
};

use crate::{
    FullyQualifiedName, PostgresPlugin,
    node::{FullyQualifiedNameBuilder, view_node},
};

const NAME: &str = "Views";
const SQL_FETCH_VIEWS: &str = "select \
    table_name \
from information_schema.views \
where \
  table_schema = $1";

#[derive(Debug, FromRow, Serialize)]
struct View {
    pub table_name: String,
}

#[derive(Debug)]
pub struct SchemaViewsNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl SchemaViewsNodeData {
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

impl NodeData for SchemaViewsNodeData {
    fn kind(&self) -> NodeKind {
        let schema = match self.fqn.clone().schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };
        return NodeKind::SchemaViews(schema);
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

pub struct SchemaViewsNodeDataHelper {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    // pub(super) schema_name: String,
    pub(super) fqn: FullyQualifiedName,
}

impl SchemaViewsNodeDataHelper {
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

    pub fn populate_view_nodes(&self, store: gio::ListStore) -> Result<(), SiloError> {
        info!("SchemaViewsNodeDataHelper::populate_view_nodes()");

        let store_clone = store.clone();
        let plugin = self.plugin.clone();
        let dsn = self.parent.dsn();
        let parent = self.parent.clone();
        let fqn = self.fqn.clone();

        let schema_name = match fqn.clone().schema {
            None => String::from(""),
            Some(name) => name,
        };

        let pool = match plugin.pool.get(&dsn) {
            None => {
                error!("populate_view_nodes() data source {} not found", dsn);
                return Err(SiloError::DataSourceError);
            }
            Some(pool) => pool.clone(),
        };

        glib::MainContext::default().spawn_local(async move {
            let runtime = get_runtime();
            match runtime
                .spawn(async move {
                    return match sqlx::query_as::<_, View>(SQL_FETCH_VIEWS)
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
                        "SchemaViewsNodeDataHelper::populate_view_nodes() error {:?}",
                        e
                    );
                }
                Ok(Err(e)) => {
                    error!(
                        "SchemaViewsNodeDataHelper::populate_view_nodes() error {:?}",
                        e
                    );
                }
                Ok(Ok(views)) => {
                    // debug!("views {:?}", views);

                    store_clone.remove_all();
                    views.iter().for_each(|t| {
                        // let mut fqn_mut = fqn.clone();
                        // fqn_mut.table = Some(t.table_name.clone());
                        // fqn_mut.view = Some(t.table_name.clone());

                        let node_data: Arc<dyn NodeData> = Arc::new(view_node::ViewNodeData::new(
                            plugin.clone(),
                            parent.clone(),
                            // fqn_mut.clone(),
                            FullyQualifiedNameBuilder::from(&fqn)
                                .table(t.table_name.clone())
                                .view(t.table_name.clone())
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
