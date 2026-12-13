mod executor;
mod lexer;
mod parser;
mod transaction;

use std::collections::HashMap;

use crate::executor::{ExecutionError, ExecutionResult, Executor};
use crate::lexer::{Lexer, Token, TokenizeError};
use crate::parser::{ParseError, Parser, Statement};
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub enum QueryError {
    TokenizeError(TokenizeError),
    ParseError(ParseError),
    ExecutionError(ExecutionError),
}
#[derive(Debug)]
pub enum QuerySuccess {
    Success, //WIP
}
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Database {
    data: Arc<Mutex<HashMap<String, (u64, Value)>>>,
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}

impl Database {
    pub fn new() -> Database {
        Database {
            data: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&self, key: String, value: Value) {
        let mut lock = self.data.lock().unwrap();

        let next_version = match lock.get(&key) {
            Some((v, _)) => v + 1,
            None => 1,
        };

        lock.insert(key, (next_version, value));
    }

    pub fn get(&self, key: &str) -> Option<Value> {
        self.get_versioned(key).map(|(_, v)| v)
    }

    pub fn delete(&self, key: &str) {
        let mut lock = self.data.lock().unwrap();
        lock.remove(key);
    }

    pub fn get_versioned(&self, key: &str) -> Option<(u64, Value)> {
        let lock = self.data.lock().unwrap();

        lock.get(key).cloned()
    }

    pub fn run_query(&self, command: String) -> Result<QuerySuccess, QueryError> {
        match Lexer::tokenize(command) {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                let command = parser.translate();

                match command {
                    Ok(statement) => {
                        let executor = Executor::new(self.clone());
                        match executor.execute(statement) {
                            Ok(_) => Ok(QuerySuccess::Success),
                            Err(error) => Err(QueryError::ExecutionError(error)),
                        }
                    }
                    Err(e) => Err(QueryError::ParseError(e)),
                }
            }
            Err(e) => Err(QueryError::TokenizeError(e)),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    fn text(s: &str) -> Value {
        Value::Text(s.to_string())
    }

    #[test]
    fn test_insert_and_get() {
        let db = Database::new();

        db.insert("k".to_string(), text("v"));

        assert_eq!(db.get("k"), Some(text("v")))
    }

    #[test]
    fn commit_is_visible() {
        let db = Database::new();

        let mut tnx = db.begin();
        tnx.set("k".to_string(), text("v"));
        tnx.commit().unwrap();

        assert_eq!(db.get("k"), Some(text("v")))
    }

    #[test]
    fn drop_without_commit_is_rolled_back() {
        let db = Database::new();

        {
            let mut tnx = db.begin();
            tnx.set("k".to_string(), text("v"));
        }
        assert_eq!(db.get("k"), None);
    }

    #[test]
    fn two_live_transactions() {
        let db = Database::new();
        let mut t1 = db.begin();
        let mut t2 = db.begin();

        t1.set("k".to_string(), Value::Int(1));
        t2.set("k".to_string(), Value::Int(2));

        t1.commit().unwrap();
        t2.commit().unwrap();

        assert_eq!(db.get("k"), Some(Value::Int(2)));
    }

    #[test]
    #[ignore = "commit must validate+write under one lock, and the loop must retry on Conflict"]
    fn threaded_increment_race() {
        use std::thread;

        let db = Database::new();
        db.insert("counter".to_string(), Value::Int(0));

        let n_threads = 100;
        let per_thread = 1000;

        let mut handles = vec![];

        for _ in 0..n_threads {
            let d = db.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..per_thread {
                    let mut tnx = d.begin();
                    let val = match tnx.get("counter") {
                        Some(Value::Int(n)) => n,
                        other => panic!("counter should be an Int, got {other:?}"),
                    };
                    tnx.set("counter".to_string(), Value::Int(val + 1));

                    tnx.commit();
                }
            }))
        }

        for h in handles {
            h.join().unwrap();
        }

        let got = match db.get("counter") {
            Some(Value::Int(n)) => n,
            other => panic!("counter should be an Int, got {other:?}"),
        };
        let expected = n_threads * per_thread;
        println!("expected {expected},got {got}");
        assert_eq!(expected, got);
    }
}
