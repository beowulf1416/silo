pub mod column_node;
pub mod schema_node;
pub mod schema_tables_node;
pub mod schema_views_node;
pub mod table_columns_node;
pub mod table_indexes_node;
pub mod table_node;
pub mod view_node;

#[derive(Debug, Clone)]
pub(super) struct FullyQualifiedName {
    pub schema: Option<String>,
    pub table: Option<String>,
    pub view: Option<String>,
    pub column: Option<String>,
    pub constraint: Option<String>,
}
