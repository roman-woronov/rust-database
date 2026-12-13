use crate::parser::Statement;

#[derive(Debug)]
enum ExecutionError {}

#[derive(Debug)]
enum ExecutionResult {
    Ok,
    Warning(String),
}

struct Executor {}

impl Executor {
    fn new() -> Executor {
        Executor {}
    }
    fn execute(statement: Vec<Statement>) -> Result<ExecutionResult, ExecutionError> {
        Ok(ExecutionResult::Ok)
    }
}
