mod actions;
mod components;
mod node;

use fluent_uri::Uri;
use gtk::{gdk, gio, glib, prelude::*, subclass::prelude::*};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::*;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError, get_runtime,
    node::{NodeData, NodeKind},
};

use crate::node::FullyQualifiedName;

const PLUGIN_NAME: &str = "postgres";

#[derive(Debug, Clone)]
pub struct PostgresPlugin {
    pub pool: HashMap<String, sqlx::Pool<sqlx::Postgres>>,
    sender: mpsc::Sender<silo_api::SiloMessages>,
}

impl PostgresPlugin {
    pub fn new(sender: mpsc::Sender<silo_api::SiloMessages>) -> Self {
        info!("PostgresPlugin::new()");

        gio::resources_register_include!("org.devphilplus.silo.plugins.postgres.gresource")
            .expect("failed to register postgres plugin resources");

        let css_provider = gtk::CssProvider::new();
        css_provider.load_from_resource("/org/devphilplus/silo/plugins/postgres/css/styles.css");

        gtk::style_context_add_provider_for_display(
            &gtk::gdk::Display::default().expect("Could not connect to Display"),
            &css_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        return Self {
            pool: HashMap::new(),
            sender: sender.clone(),
        };
    }

    pub fn add_pool(
        &mut self,
        name: &str,
        pool: sqlx::Pool<sqlx::Postgres>,
    ) -> Result<(), SiloError> {
        info!("PostgresPlugin::add_pool()");

        let key = String::from(name);
        if self.pool.contains_key(&key) {
            error!("PostgresPlugin::add_pool() {} already added", key);
            return Err(SiloError::DataSourceExistsError);
        }
        self.pool.insert(String::from(name), pool);

        debug!("PostgresPlugin::add_pool() pool {:?}", self.pool);

        return Ok(());
    }

    //     pub fn fetch_schema_nodes_todo(&self, node: Arc<dyn NodeData>) -> Vec<Arc<dyn NodeData>> {
    //         info!("PostgresPlugin::fetch_schema_nodes()");
    //
    //         let dsn = node.dsn();
    //
    //         let mut nodes = vec![];
    //         let nd: Arc<dyn NodeData> = Arc::new(SchemaNodeData {
    //             plugin: self.clone(),
    //             dsn: dsn.clone(),
    //             name: String::from("Tables"),
    //         });
    //         nodes.push(nd);
    //
    //         let nd: Arc<dyn NodeData> = Arc::new(SchemaNodeData {
    //             plugin: self.clone(),
    //             dsn: dsn.clone(),
    //             name: String::from("Views"),
    //         });
    //         nodes.push(nd);
    //
    //         let nd: Arc<dyn NodeData> = Arc::new(SchemaNodeData {
    //             plugin: self.clone(),
    //             dsn: dsn.clone(),
    //             name: String::from("Users"),
    //         });
    //         nodes.push(nd);
    //
    //         return nodes;
    //     }
}

impl Plugin for PostgresPlugin {
    //     fn set_sender(&self, sender: mpsc::Sender<silo_api::SiloMessages>) {
    //         info!("PostgresPlugin::set_sender()");
    //
    //         self.sender
    //     }

    fn name(&self) -> String {
        return String::from(PLUGIN_NAME);
    }

    fn add_connection(&self, name: &str, uri: &Uri<&str>) {
        info!("PostgresPlugin::add_connection()");
    }

    fn build_connection_editor(&self) -> gtk::Widget {
        info!("PostgresPlugin::build_connection_editor()");

        let editor =
            crate::components::connection_editor::ConnectionEditor::new(self.sender.clone());
        editor.set_plugin(self.clone());
        return editor.upcast();
    }

    fn populate_child_nodes(
        &self,
        parent_node: Arc<dyn NodeData>,
        store: gio::ListStore,
    ) -> Result<(), SiloError> {
        info!("PostgresPlugin::populate_child_nodes()");

        let node_kind = parent_node.kind();
        match node_kind {
            NodeKind::DataSource => {
                let helper = node::schema_node::SchemaNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node.clone(),
                    FullyQualifiedName {
                        schema: None,
                        table: None,
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_schema_nodes(store);
            }
            NodeKind::Schema(schema) => {
                let helper = node::schema_node::SchemaNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: None,
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_schema_object_nodes(store);
            }
            NodeKind::SchemaTables(schema) => {
                let helper = node::schema_tables_node::SchemaTablesNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    // schema_name,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: None,
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_table_nodes(store);
            }
            NodeKind::SchemaViews(schema) => {
                let helper = node::schema_views_node::SchemaViewsNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    // schema_name,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: None,
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_view_nodes(store);
            }
            NodeKind::TableColumns(schema, table) => {
                let helper = node::table_columns_node::TableColumnsNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    // schema_name,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: Some(table),
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );

                return helper.populate_table_column_nodes(store);
            }
            NodeKind::Table(schema, table) => {
                let helper = node::table_node::TableNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    // schema_name,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: Some(table),
                        view: None,
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_table_object_nodes(store);
            }
            NodeKind::View(schema, table) => {
                let helper = node::view_node::ViewNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    // schema_name,
                    FullyQualifiedName {
                        schema: Some(schema),
                        table: None,
                        view: Some(table),
                        column: None,
                        constraint: None,
                    },
                );
                return helper.populate_column_nodes(store);
            }
            _ => {
                debug!("unhandled NodeKind {:?}", node_kind);
            }
        }

        // todo
        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn it_works() {
    //     let result = add(2, 2);
    //     assert_eq!(result, 4);
    // }
}
