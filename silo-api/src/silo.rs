use std::collections::HashMap;
use tracing::info;

use super::Plugin;
// use crate::plugins::*;

#[derive(Debug)]
pub struct Silo {
    plugins: HashMap<String, Box<dyn Plugin>>,
}

impl Silo {
    pub fn new() -> Self {
        let mut plugins = HashMap::new();

        // let plugin: Box<dyn Plugin> = Box::new(postgres_plugin::PostgresPlugin::new());
        // plugins.insert(String::from("postgres"), plugin);

        return Self { plugins: plugins };
    }

    pub fn register_plugin(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.insert(plugin.name(), plugin);
    }

    pub fn get_plugin(&self, plugin_name: &String) -> Option<&Box<dyn Plugin>> {
        info!("Silo::get_plugin()");

        return self.plugins.get(plugin_name);
    }
}
