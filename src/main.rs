mod minidb;
mod scanner;
mod parser;
mod page;
mod disk_manager;
mod record;

use std::path::PathBuf;

use minidb::MiniDB;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = MiniDB::builder();
    if let Some(path) = std::env::var_os("DATA_PATH") {
        builder = builder.path(PathBuf::from(path));
    }
    let mut minidb = builder.build()?;
    minidb.start();
    Ok(())
}
