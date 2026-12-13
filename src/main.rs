use rust_database::{Database, QueryError, QuerySuccess, Value};

fn main() {
    let db = Database::new();

    let mut tx = db.begin();
    tx.set("name".to_string(), Value::Text("alice".to_string()));

    tx.commit().unwrap();

    match db.run_query("insert name2 Artemis".to_string()) {
        Ok(_) => {
            println!("Query was successfully executed");
        }
        Err(e) => {
            eprintln!("{:#?}", e);
        }
    }
    match db.run_query("select name2".to_string()) {
        Ok(_) => {
            println!("Query was successfully executed");
        }
        Err(e) => {
            eprintln!("{:#?}", e);
        }
    };
    match db.run_query("select name".to_string()) {
        Ok(_) => {
            println!("Query was successfully executed");
        }
        Err(e) => {
            eprintln!("{:#?}", e);
        }
    };
}
