use std::sync::Arc;

use crate::Plugin;

#[derive(Debug, Clone)]
pub enum NodeKind {
    DataSource,
    Schema,
    SchemaObject,
    SchemaTable,
    SchemaTables,
    SchemaView,
    SchemaViews,
    SchemaUser,
    SchemaUsers,
    Table,
    Column,
    View,
    Function,
    Procedure,
}

pub trait NodeData: std::fmt::Debug {
    fn name(&self) -> String;
    fn dsn(&self) -> String;
    fn kind(&self) -> NodeKind;
    // fn nodes(&self) -> Vec<Box<dyn NodeData>>;
    // fn set_plugin(&self, plugin: Arc<dyn Plugin>);
    fn get_plugin(&self) -> Arc<dyn Plugin>;
    fn get_parent_node(&self) -> Option<Arc<dyn NodeData>>;
}

#[derive(Debug, Clone)]
pub struct DataSource {
    pub plugin: Arc<dyn Plugin>,
    pub dsn: String,
    pub name: String,
    pub json: serde_json::Value,
    pub kind: NodeKind,
}

impl DataSource {
    pub fn new(plugin: Arc<dyn Plugin>, dsn: &str, name: &str, json: serde_json::Value) -> Self {
        return Self {
            plugin: plugin,
            dsn: String::from(dsn),
            name: String::from(name),
            json: json,
            kind: NodeKind::DataSource,
        };
    }
}
