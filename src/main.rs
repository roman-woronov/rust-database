use rust_database::{Database, Value};

fn main() {
    let db = Database::new();

    let mut tx = db.begin();
    tx.set("name".to_string(), Value::Text("alice".to_string()));

    println!("inside tx {:?}", tx.get("name"));
    println!("outside tx: {:?}", db.get("name"));

    tx.commit().unwrap();
    println!("after commit: {:?}", db.get("name"));
}
