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

    fn exec_select(args : Vec<String>){
        print!()
    }

    fn execute(statement: Statement) -> Result<ExecutionResult, ExecutionError> {

        match statement {
            Statement::Select {  } => {} }
        Ok(ExecutionResult::Ok)
    }
}
