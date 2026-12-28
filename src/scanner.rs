pub struct Scanner {
    input_stream: Box<dyn std::io::BufRead>,
}

impl Scanner {
    pub fn new(input_stream: Box<dyn std::io::BufRead>) -> Self {
        Self {
            input_stream,
        }
    }

    pub fn hasNextLine(&mut self) -> bool {
        !self.input_stream.fill_buf().unwrap().is_empty()
    }

    pub fn nextLine(&mut self) -> String {
        let mut line = String::new();
        self.input_stream.read_line(&mut line).unwrap();
        line
    }
}
