pub mod components;
pub mod node;
pub mod silo;

use fluent_uri::Uri;
use gtk::gio;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use tokio::sync::oneshot::Sender;
// use tokio::sync::oneshot::Sender;

use std::sync::OnceLock;
use tokio::runtime::Runtime;

use crate::node::NodeData;

pub trait Plugin: std::fmt::Debug {
    fn name(&self) -> String;
    fn add_connection(&self, name: &str, uri: &Uri<&str>);
    fn build_connection_editor(&self) -> gtk::Widget;
    fn populate_child_nodes(
        &self,
        parent_node: Arc<dyn NodeData>,
        store: gio::ListStore,
    ) -> Result<(), SiloError>;
}

#[derive(Debug)]
pub enum SiloPluginMessages {
    Password(String),
}

pub type PluginName = String;
pub type UserName = String;

#[derive(Debug, Clone)]
pub enum SiloMessages {
    ApplicationExit,
    ApplicationExitRequest,
    RequestPassword(
        Option<UserName>,
        Arc<Mutex<Option<Sender<SiloPluginMessages>>>>,
    ),
    DataSourceNew(PluginName),
    DataSourceAdd(crate::node::DataSource),
    DataSourcesSave,
}

#[derive(Error, Debug)]
pub enum SiloError {
    #[error("channel error")]
    ChannelError,
    #[error("data source error")]
    DataSourceError,
    #[error("data source already exists")]
    DataSourceExistsError,
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub fn get_runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| Runtime::new().expect("Failed to start Tokio runtime"))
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
