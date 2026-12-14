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
    pub id: i64,
    pub data: Arc<Mutex<HashMap<String, (u64, Value)>>>,
}
