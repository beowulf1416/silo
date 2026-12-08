mod postgres_plugin;

use std::collections::HashMap;

pub trait Plugin {}

pub struct PluginManager {
    plugins: HashMap<String, Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        let mut plugins = HashMap::new();

        let plugin: Box<dyn Plugin> = Box::new(postgres_plugin::PostgresPlugin::new());
        plugins.insert(String::from("postgres"), plugin);

        return Self { plugins: plugins };
    }
}
