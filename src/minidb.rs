use crate::record::Record;
use crate::scanner::Scanner;
use crate::parser::SimpleParser;
use crate::disk_manager::DiskManager;
use crate::page::Page;

use std::io::Write;
use std::collections::hash_map::Entry;
use std::println;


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
        db.init()?;
        Ok(db)
    }
}

pub struct MiniDB {
    db: std::collections::HashMap<String, String>,
    scanner: Scanner,
    parser: SimpleParser,
    disk_manager: DiskManager,
}

impl MiniDB {
    pub fn builder() -> MiniDBBuilder {
        MiniDBBuilder::new()
    }

    fn init(&mut self) -> std::io::Result<()> {
        self.load_from_file()?;
        println!("Welcome to minindb!");
        Ok(())
    }

    fn load_from_file(&mut self) -> std::io::Result<()> {
        if self.disk_manager.get_page_count()? == 0 {
            return Ok(());
        }
        let page = self.disk_manager.read_page(0)?;
        let mut buffer: &[u8] = page.get_data();
        let mut records = Vec::new();
        while !buffer.is_empty() {
            if buffer.starts_with(&[0u8, 0u8]) {
                break ;
            }
            records.push(Record::deserialize(&mut buffer)?);
        }
        self.db = records.into_iter()
            .map(|record| (record.key, record.value))
            .collect();
            println!("Loaded records from file.");
            Ok(())
        }

    fn save_to_file(&mut self) {
        let records: Vec<Record> = self.db.iter()
            .map(|(key, value)| Record::new(key.clone(), value.clone()))
            .collect();
        let data: Vec<u8> = records.iter()
            .flat_map(Record::serialize)
            .collect();
        let mut page_data = [0u8; Page::PAGE_SIZE];
        page_data[..data.len()].copy_from_slice(&data);
        let page = Page::new(page_data);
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
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.entry(key.clone()) {
            Entry::Occupied(_) => {
                eprintln!("Key already exists: {}", key);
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
        entries.sort_by_key(|(key, _)| *key);
        for (key, value) in entries {
            println!("({}, {})", key, value);
        }
    }

    fn select(&self, key: &str) {
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.get(&key) {
            Some(value) => println!("({}, {})", key, value),
            None => eprintln!("Record not found."),
        }
    }

    fn update(&mut self, key: &str, value: &str) {
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.get_mut(&key) {
            Some(v) => {
                *v = value.to_string();
                self.save_to_file();
                println!("Updated and saved to disk.")
            },
            None => eprintln!("Record not found."),
        }
    }

    fn delete(&mut self, key: &str) {
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        match self.db.remove(&key) {
            Some(_) => {
                self.save_to_file();
                println!("Deleted and saved to disk.")
            },
            None => eprintln!("Record not found."),
        }
    }
}
