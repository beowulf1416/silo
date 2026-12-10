pub mod column_node;
pub mod constraint_node;
pub mod index_node;
pub mod schema_node;
pub mod schema_tables_node;
pub mod schema_views_node;
pub mod table_columns_node;
pub mod table_indexes_node;
pub mod table_node;
pub mod table_sequences_node;
pub mod view_node;

#[derive(Debug, Clone)]
pub(super) struct FullyQualifiedName {
    pub schema: Option<String>,
    pub table: Option<String>,
    pub view: Option<String>,
    pub column: Option<String>,
    pub constraint: Option<String>,
    pub index: Option<String>,
}

pub(super) struct FullyQualifiedNameBuilder {
    schema: Option<String>,
    table: Option<String>,
    view: Option<String>,
    column: Option<String>,
    constraint: Option<String>,
    index: Option<String>,
}

impl FullyQualifiedNameBuilder {
    pub fn builder() -> Self {
        return Self {
            schema: None,
            table: None,
            view: None,
            column: None,
            constraint: None,
            index: None,
        };
    }

    pub fn from(fqn: &FullyQualifiedName) -> Self {
        return Self {
            schema: fqn.schema.clone(),
            table: fqn.table.clone(),
            view: fqn.view.clone(),
            column: fqn.column.clone(),
            constraint: fqn.constraint.clone(),
            index: fqn.index.clone(),
        };
    }

    pub fn schema(&self, name: String) -> Self {
        return Self {
            schema: Some(name.clone()),
            table: self.table.clone(),
            view: self.view.clone(),
            column: self.column.clone(),
            constraint: self.constraint.clone(),
            index: self.index.clone(),
        };
    }

    pub fn table(&self, name: String) -> Self {
        return Self {
            schema: self.schema.clone(),
            table: Some(name.clone()),
            view: self.view.clone(),
            column: self.column.clone(),
            constraint: self.constraint.clone(),
            index: self.index.clone(),
        };
    }

    pub fn view(&self, name: String) -> Self {
        return Self {
            schema: self.schema.clone(),
            table: self.table.clone(),
            view: Some(name.clone()),
            column: self.column.clone(),
            constraint: self.constraint.clone(),
            index: self.index.clone(),
        };
    }

    pub fn column(&self, name: String) -> Self {
        return Self {
            schema: self.schema.clone(),
            table: self.table.clone(),
            view: self.view.clone(),
            column: Some(name.clone()),
            constraint: self.constraint.clone(),
            index: self.index.clone(),
        };
    }

    pub fn constraint(&self, name: &String) -> Self {
        return Self {
            schema: self.schema.clone(),
            table: self.table.clone(),
            view: self.view.clone(),
            column: self.column.clone(),
            constraint: Some(name.clone()),
            index: self.index.clone(),
        };
    }

    pub fn index(&self, name: String) -> Self {
        return Self {
            schema: self.schema.clone(),
            table: self.table.clone(),
            view: self.view.clone(),
            column: self.column.clone(),
            constraint: self.constraint.clone(),
            index: Some(name.clone()),
        };
    }

    pub fn build(&self) -> FullyQualifiedName {
        return FullyQualifiedName {
            schema: self.schema.clone(),
            table: self.table.clone(),
            view: self.view.clone(),
            column: self.column.clone(),
            constraint: self.constraint.clone(),
            index: self.index.clone(),
        };
    }
}
