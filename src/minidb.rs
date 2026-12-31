use crate::scanner::Scanner;
use crate::parser::SimpleParser;
use crate::disk_manager::DiskManager;
use crate::page::Page;

use std::io::Write;
use std::collections::hash_map::Entry;


pub struct MiniDBBuilder {
    path: std::path::PathBuf,
}

impl MiniDBBuilder {
    pub fn new() -> Self {
        // 初期値が特にない場合 #[derive(Default)] で Self::default()
        Self {
            path: std::path::PathBuf::from("data/mini.db")
        }
    }

    pub fn path(mut self, p: std::path::PathBuf) -> Self {
        self.path = p;
        self
    }

    pub fn build(self) -> std::io::Result<MiniDB> {
        let mut db = MiniDB {
            db: std::collections::HashMap::new(),
            scanner: Scanner::new(Box::new(std::io::stdin().lock())),
            parser: SimpleParser::new(),
            disk_manager: DiskManager::new(&self.path)?
        };
        db.init();
        Ok(db)
    }
}

pub struct MiniDB {
    db: std::collections::HashMap<u64, String>,
    scanner: Scanner,
    parser: SimpleParser,
    disk_manager: DiskManager,
}

impl MiniDB {
    pub fn builder() -> MiniDBBuilder {
        MiniDBBuilder::new()
    }

    fn init(&mut self) {
        self.load_from_file();
        println!("Welcome to minindb!");
    }

    fn load_from_file(&mut self) {
        let page = match self.disk_manager.read_page(0) {
            Ok(page) => page,
            Err(e) => {
                eprintln!("Failed to load database: {}", e);
                return ;
            }
        };
        let content = match std::str::from_utf8(page.get_data()) {
            Ok(content) => content.trim_end_matches('\0'),
            Err(e) => {
                eprintln!("Invalid UTF-8: {}", e);
                return;
            }
        };

        self.db = content.lines()
            .filter_map(|line| {
                let (key, value) = line.split_once(", ")?;
                let id = key.parse::<u64>().ok()?;
                Some((id, value.to_string()))
            })
            .collect();
        println!("Loaded records from file.");
    }

    fn save_to_file(&mut self) {
        let lines: Vec<String> = self.db.iter()
            .map(|(key, value)| format!("{}, {}", key, value))
            .collect();
        let content = lines.join("\n") + "\n";
        let mut data = [0u8; Page::PAGE_SIZE];
        data[..content.len()].copy_from_slice(content.as_bytes());
        let page = Page::new(data);
        if let Err(e) = self.disk_manager.write_page(0, &page) {
            eprintln!("Failed to save database: {}", e);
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
                self.save_to_file();
                println!("Inserted and saved to disk.")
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
            Some(v) => {
                *v = value.to_string();
                self.save_to_file();
                println!("Updated and saved to disk.")
            },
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
            Some(_) => {
                self.save_to_file();
                println!("Deleted and saved to disk.")
            },
            None => eprintln!("Record not found."),
        }
    }

}
