use crate::lexer::DataType;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct DataTable {
    pub name: String,
    pub id: usize,
    pub schema: HashMap<String, DataType>,
    pub data: Arc<Mutex<HashMap<String, (u64, Option<Value>)>>>,
}

impl DataTable {
    pub fn new(name: String, id: usize, columns: Vec<(String, DataType)>) -> DataTable {
        DataTable {
            name,
            id,
            schema: columns.into_iter().collect(),
            data: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
