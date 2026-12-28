use crate::scanner::Scanner;
use crate::parser::SimpleParser;
use std::io::Write;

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

            if (!self.scanner.hasNextLine()) {
                break ;
            }

            let tokens = self.parser.parse(self.scanner.nextLine());
             println!("tokens: {:?}", tokens);
            let command = self.parser.getCommand(tokens);
            println!("command: {}", command);
        }
    }
}
