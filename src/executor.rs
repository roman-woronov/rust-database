use crate::parser::Statement;
use crate::transaction::CommitErr;
use crate::{Database, Value};
use std::num::ParseIntError;

#[derive(Debug)]
pub enum ExecutionError {
    CommitFailed(CommitErr),
}

#[derive(Debug)]
pub enum ExecutionResult {
    Ok,
    Warning(String),
}

#[derive(Debug, Clone)]
pub(crate) struct Executor {
    db: Box<Database>,
}

impl Executor {
    pub(crate) fn new(db: Database) -> Executor {
        Executor { db: Box::new(db) }
    }

    fn exec_select(&self, args: Vec<String>) {
        for ident in args {
            match self.db.get(&ident) {
                Some(value) => {
                    print!("{:?}: {:?}\n", ident, value);
                }
                None => {
                    print!("{:?}: None\n", ident);
                }
            }
        }
    }

    fn exec_insert(&self, key: String, value: String) -> Result<(), ExecutionError> {
        let mut tx = self.db.begin();

        match value.parse::<i64>() {
            Ok(num) => tx.set(key, Value::Int(num)),
            Err(_) => tx.set(key, Value::Text(value)),
        }
        match tx.commit() {
            Ok(_) => Ok(()),
            Err(e) => Err(ExecutionError::CommitFailed(e)),
        }
    }

    pub(crate) fn execute(&self, statement: Statement) -> Result<ExecutionResult, ExecutionError> {
        match statement {
            Statement::Select { keys } => self.exec_select(keys),
            Statement::Insert { key, value } => self.exec_insert(key, value)?,
        }
        Ok(ExecutionResult::Ok)
    }
}
