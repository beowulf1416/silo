#[derive(Debug, Clone)]
pub struct DataSource {
    pub plugin_name: String,
    pub name: String,
    pub json: serde_json::Value,
}

impl DataSource {
    pub fn new(plugin_name: &str, name: &str, json: serde_json::Value) -> Self {
        return Self {
            plugin_name: String::from(plugin_name),
            name: String::from(name),
            json: json,
        };
    }
}
