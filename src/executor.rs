use crate::parser::Statement;
use crate::{Database, Value};

#[derive(Debug)]
pub enum ExecutionError {}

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

    pub(crate) fn execute(&self, statement: Statement) -> Result<ExecutionResult, ExecutionError> {
        match statement {
            Statement::Select { keys } => self.exec_select(keys),
        }
        Ok(ExecutionResult::Ok)
    }
}
