use crate::scanner::Scanner;
use crate::parser::SimpleParser;

use std::io::Write;
use std::collections::hash_map::Entry;

pub struct MiniDB {
    db: std::collections::HashMap<u64, String>,
    scanner: Scanner,
    parser: SimpleParser,
}

impl MiniDB {
    pub fn new() -> Self {
        println!("Welcome to minindb!");
        Self {
            db: std::collections::HashMap::new(),
            scanner: Scanner::new(Box::new(std::io::stdin().lock())),
            parser: SimpleParser::new(),
        }
    }

    pub fn start(&mut self) {
        loop {
            print!("minidb > ");
            std::io::stdout().flush().unwrap();

            if !self.scanner.has_next_line() {
                break ;
            }

            let tokens = self.parser.parse(self.scanner.next_line());
            let command = self.parser.get_command(&tokens);

            match command.as_str() {
                "" => continue,
                "insert" if tokens.len() == 3 => { self.insert(&tokens[1], &tokens[2]) }
                "select" if tokens.len() == 1 => { self.select_all() }
                "select" if tokens.len() == 2 => { self.select(&tokens[1]) }
                "update" if tokens.len() == 3 => { self.update(&tokens[1], &tokens[2]) }
                "delete" if tokens.len() == 2 => { self.delete(&tokens[1]) }
                "exit" => { println!("Bye!"); break ; }
                _ => println!("Invalid command"),
            }
        }
    }

    fn insert(&mut self, key: &str, value: &str) {
        let id: u64 = match self.parser.parse_key(key) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.entry(id) {
            Entry::Occupied(_) => {
                eprintln!("Key already exists: {}", id);
            },
            Entry::Vacant(entry) => {
                entry.insert(value.to_string());
                println!("Inserted.")
            }
        }
    }

    fn select_all(&self) {
        let mut entries: Vec<_> = self.db.iter().collect();
        entries.sort_by_key(|(key, _)| **key);
        for (key, value) in entries {
            println!("({}, {})", key, value);
        }
    }

    fn select(&self, key: &str) {
        let id: u64 = match self.parser.parse_key(key) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.get(&id) {
            Some(value) => println!("({}, {})", id, value),
            None => eprintln!("Record not found."),
        }
    }

    fn update(&mut self, key: &str, value: &str) {
        let id: u64 = match self.parser.parse_key(key) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.get_mut(&id) {
            Some(v) => *v = value.to_string(),
            None => eprintln!("Record not found."),
        }
    }

    fn delete(&mut self, key: &str) {
        let id: u64 = match self.parser.parse_key(key) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
         match self.db.remove(&id) {
            Some(_) => println!("Deleted:."),
            None => eprintln!("Record not found."),
        }
    }

}
