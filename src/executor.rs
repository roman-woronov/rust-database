use crate::data_table::DataTable;
use crate::lexer::DataType;
use crate::parser::Statement;
use crate::transaction::CommitErr;
use crate::{Database, QueryError, Value};
use std::num::ParseIntError;

#[derive(Debug)]
pub enum ExecutionError {
    CommitFailed(CommitErr),
    // Boxed because QueryError already contains ExecutionError.
    Query(Box<QueryError>),
}

#[derive(Debug)]
pub enum ExecutionSuccess {
    Success {
        rows_affected: usize,
        warnings: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct Executor {
    db: Box<Database>,
}

impl Executor {
    pub(crate) fn new(db: Database) -> Executor {
        Executor { db: Box::new(db) }
    }

    fn exec_select(
        &self,
        table_name: &str,
        args: Vec<String>,
    ) -> Result<ExecutionSuccess, ExecutionError> {
        for ident in args {
            match self.db.get(table_name, &ident) {
                Some(value) => {
                    print!("{:?}: {:?}\n", ident, value);
                }
                None => {
                    print!("{:?}: None\n", ident);
                }
            }
        }
        Ok(ExecutionSuccess::Success {
            rows_affected: 0,
            warnings: Vec::new(),
        })
    }

    fn exec_insert(
        &self,
        table_name: &str,
        key: String,
        value: String,
    ) -> Result<ExecutionSuccess, ExecutionError> {
        let mut tx = self.db.begin();

        match value.parse::<i64>() {
            Ok(num) => tx.set(key, Value::Int(num)),
            Err(_) => tx.set(key, Value::Text(value)),
        }
        match tx.commit(table_name) {
            Ok(_) => Ok(ExecutionSuccess::Success {
                rows_affected: 1,
                warnings: Vec::new(),
            }),
            Err(e) => Err(ExecutionError::CommitFailed(e)),
        }
    }

    fn exec_create_table(
        &self,
        table_name: String,
        columns: Vec<(String, DataType)>,
    ) -> Result<ExecutionSuccess, ExecutionError> {
        match self.db.create_table(&table_name, columns) {
            Ok(_) => Ok(ExecutionSuccess::Success {
                rows_affected: 0,
                warnings: Vec::new(),
            }),
            Err(e) => Err(ExecutionError::Query(Box::new(e))),
        }
    }
    pub(crate) fn execute(&self, statement: Statement) -> Result<ExecutionSuccess, ExecutionError> {
        match statement {
            Statement::Select { table, keys } => self.exec_select(&table, keys),
            Statement::Insert { table, key, value } => self.exec_insert(&table, key, value),
            Statement::CreateTable { table, columns } => self.exec_create_table(table, columns),
        }
    }
}
