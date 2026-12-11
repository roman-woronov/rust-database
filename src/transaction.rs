use crate::{Database, Value};
use std::collections::HashMap;



#[derive(Debug)]
pub enum CommitErr {
    Conflict,
}

// #[derive(Debug)]
// enum Pending{
//     Write(Value),
//     Delete,
// }

#[derive(Debug)]
pub struct Transaction {
    db: Database,
    pending: HashMap<String, Option<Value>>,
    reads: HashMap<String, Option<u64>>,
}

impl Database {
    pub fn begin(&self) -> Transaction {
        Transaction {
            db: self.clone(), //clones reference
            pending: HashMap::new(),
            reads: HashMap::new(),
        }
    }
}


impl Transaction {
    pub fn set(&mut self, key: String, value: Value) {
        self.pending.insert(key, Some(value));
    }


    pub fn get(&mut self, key: &str) -> Option<Value> {
        match self.pending.get(key) {
            //found, contains something
            Some(Some(v)) => Some(v.clone()),
            //found, but contains NULL
            Some(None) => None,
            // value wasn't found
            None => {
                let found = self.db.get_versioned(key);

                let seen: Option<u64> = found.as_ref().map(|(ver, _)| *ver);

                self.reads.entry(key.to_string()).or_insert(seen);

                found.map(|(_, val)| val)
            }
        }
    }

    pub fn delete(&mut self, key: String) {
        self.pending.insert(key, None);
    }

    pub fn commit(self) -> Result<(), CommitErr> {
        for (key, seen_version) in &self.reads {
            let current_version = self.db.get_versioned(key).map(|(ver, _)| ver);
            if *seen_version != current_version {
                return Err(CommitErr::Conflict);
            }
        }

        for (key, value) in self.pending {
            match value {
                Some(v) => self.db.insert(key, v),
                None => self.db.delete(&key),
            }
        }

        Ok(())
    }
}
