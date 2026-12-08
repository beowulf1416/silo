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
                    parent_node,
                );
                return helper.populate_schema_nodes(store);
            }
            NodeKind::Schema => {
                let helper = node::schema_node::SchemaNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                );
                return helper.populate_schema_object_nodes(store);
            }
            NodeKind::SchemaTables => {
                let schema_name = match parent_node.get_parent_node() {
                    None => String::from(""),
                    Some(node) => node.name(),
                };

                let helper = node::schema_tables_node::SchemaTablesNodeDataHelper::new(
                    Arc::new(self.clone()),
                    parent_node,
                    schema_name,
                );
                return helper.populate_table_nodes(store);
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
