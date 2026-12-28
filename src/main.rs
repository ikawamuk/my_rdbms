use std::io::Write;
struct Scanner {
    input_stream: Box<dyn std::io::BufRead>,
}

impl Scanner {
    fn new(input_stream: Box<dyn std::io::BufRead>) -> Self {
        Self {
            input_stream,
        }
    }

    fn hasNextLine(&mut self) -> bool {
        !self.input_stream.fill_buf().unwrap().is_empty()
    }

    fn nextLine(&mut self) -> String {
        let mut line = String::new();
        self.input_stream.read_line(&mut line).unwrap();
        line
    }
}

struct SimpleParser {}

impl SimpleParser {
    fn new() -> Self { Self {} }

    fn parse(&self, str: String) -> Vec<String> {
        vec!["TEST".to_string(), "INPUT".to_string()]
    }

    fn getCommand(&self, tokens: Vec<String>) -> String {
        "TEST".to_string()
    }
}

struct MiniDB {
    db: std::collections::HashMap<u64, String>,
    scanner: Scanner,
    parser: SimpleParser,
}

impl MiniDB {
    fn new() -> Self {
        println!("Welcome to minindb!");
        Self {
            db: std::collections::HashMap::new(),
            scanner: Scanner::new(Box::new(std::io::stdin().lock())),
            parser: SimpleParser::new(),
        }
    }

    fn start(&mut self) {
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

fn main() {
    let mut minidb = MiniDB::new();
    minidb.start();
}
