use rust_database::{Database, QueryError, QuerySuccess, Value};
use std::io;
use std::io::Write;
fn main() -> io::Result<()> {
    let db = Database::new();

    let mut line = String::new();
    loop {
        print!("> ");
        io::stdout().flush()?;
        line.clear();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let input = line.trim();

        match db.run_query(input.to_string()) {
            Ok(_) => {
                println!("Query was successfully executed");
            }
            Err(e) => {
                eprintln!("{:#?}", e);
            }
        }
    }

    Ok(())
}
