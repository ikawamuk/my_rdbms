mod minidb;
mod scanner;
mod parser;

use minidb::MiniDB;

fn main() {
    let mut minidb = MiniDB::new();
    minidb.start();
}
