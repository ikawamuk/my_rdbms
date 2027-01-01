use crate::record::Record;
use crate::scanner::Scanner;
use crate::parser::SimpleParser;
use crate::disk_manager::DiskManager;
use crate::page::Page;

use std::io::Write;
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
            page: Page::new(),
            scanner: Scanner::new(Box::new(std::io::stdin().lock())),
            parser: SimpleParser::new(),
            disk_manager: DiskManager::new(&self.path)?
        };
        db.init()?;
        Ok(db)
    }
}

pub struct MiniDB {
    page: Page,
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
        self.page = self.disk_manager.read_page(0)?;
        Ok(())
    }

    fn save_to_file(&mut self) {
        if let Err(e) = self.disk_manager.write_page(0, &self.page) {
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
                "select" if tokens.len() == 2 => { self.select(&tokens[1]); }
                "update" if tokens.len() == 3 => { self.update(&tokens[1], &tokens[2]) }
                "delete" if tokens.len() == 2 => { self.delete(&tokens[1]); }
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
        let record: Record = Record::new(key, value.to_string());
        self.page.insert_record(record);
        self.save_to_file();
    }

    fn select_all(&self) {
        // let page_count = self.disk_manager.get_page_count()?;
        let page: Page = match self.disk_manager.read_page(0) {
            Ok(page) => page,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        let lp_count = page.get_line_pointer_count();
        for i in 0..lp_count {
            let record = match page.get_record(i as u64) {
                Ok(record) => record,
                Err(e) => {
                    eprintln!("{}", e);
                    return;
                }
            };
            println!("({}, {})", record.key, record.value);
        }
    }

    fn select(&self, key: &str) -> Option<()> {
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return None;
            }
        };
        let page: Page = self.disk_manager.read_page(0).ok()?;
        let lp_count: usize = page.get_line_pointer_count();
        for i in 0..lp_count {
            let record: Record = page.get_record(i as u64).ok()?;
            if record.key == key {
                println!("({}, {})", record.key, record.value);
                return Some(());
            }
        }
        None
    }

    fn update(&mut self, key: &str, value: &str) {
        let mut page: Page = match self.disk_manager.read_page(0) {
            Ok(page) => page,
            Err(e) => {
                eprintln!("{}", e);
                return ;
            }
        };
        page.update_record(0, Record::new(key.to_string(), value.to_string()));
        self.save_to_file();
    }

    fn delete(&mut self, key: &str) -> Option<()> {
        let key: String = match self.parser.parse_key(key) {
            Ok(_) => key.to_string(),
            Err(e) => {
                eprintln!("{}", e);
                return None;
            }
        };
        let mut page: Page = self.disk_manager.read_page(0).ok()?;
        let lp_count: usize = page.get_line_pointer_count();
        for i in 0..lp_count {
            let record: Record = page.get_record(i as u64).ok()?;
            if record.key == key {
                page.delete_record(i as u64);
                return Some(());
            }
        }
        self.save_to_file();
        Some(())
    }
}
