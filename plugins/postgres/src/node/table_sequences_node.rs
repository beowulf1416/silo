use gtk::{gio, glib};
use serde::Serialize;
use sqlx::{Arguments, prelude::FromRow};
use std::sync::Arc;
use tracing::{debug, error, info};

use silo_api::{
    Plugin, SiloError,
    components::*,
    get_runtime,
    node::{NodeData, NodeKind},
};

use crate::{PostgresPlugin, node::*};

const NAME: &str = "Indexes";
const SQL_FETCH_SEQUENCES: &str = "
select \
    ns.nspname AS schema_name, \
    cls.relname AS sequence_name, \
    pg_get_userbyid(cls.relowner) AS owner \
from pg_class cls \
    join pg_namespace ns ON ns.oid = cls.relnamespace \
where
    cls.relkind = 'S' -- 'S' filters specifically for sequences \
    and ns.nspname = $1";

#[derive(Debug, FromRow, Serialize)]
struct TableSequence {
    pub schema_name: String,
    pub sequence_name: String,
}

#[derive(Debug)]
pub struct TableSequencesNodeData {
    pub(super) plugin: Arc<PostgresPlugin>,
    pub(super) parent: Arc<dyn NodeData>,
    pub(super) fqn: FullyQualifiedName,
}

impl TableSequencesNodeData {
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
}

impl NodeData for TableSequencesNodeData {
    fn kind(&self) -> NodeKind {
        let schema = match self.fqn.clone().schema {
            None => String::from("unknown"),
            Some(schema) => schema,
        };

        let table = match self.fqn.clone().table {
            None => String::from("unknown"),
            Some(table) => table,
        };

        return NodeKind::TableIndexes {
            schema: schema,
            table: table,
        };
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
