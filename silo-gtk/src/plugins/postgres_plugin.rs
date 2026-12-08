use super::Plugin;

pub struct PostgresPlugin {}

impl PostgresPlugin {
    pub fn new() -> Self {
        return Self {};
    }
}

impl Plugin for PostgresPlugin {}
