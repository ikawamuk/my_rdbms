pub struct SimpleParser {}

impl SimpleParser {
    pub fn new() -> Self { Self {} }

    pub fn parse(&self, str: String) -> Vec<String> {
        vec!["TEST".to_string(), "INPUT".to_string()]
    }

    pub fn getCommand(&self, tokens: Vec<String>) -> String {
        "TEST".to_string()
    }
}
