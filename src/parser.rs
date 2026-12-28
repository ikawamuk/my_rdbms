pub struct SimpleParser {}

impl SimpleParser {
    pub fn new() -> Self { Self {} }

    pub fn parse(&self, input: String) -> Vec<String> {
        let mut tokens: Vec<String> = input.split_whitespace()
            .map(|s| s.to_string())
            .collect();
        if !tokens.is_empty() {
            tokens[0] = tokens[0].to_lowercase();
        }
        tokens
    }

    pub fn get_command(&self, tokens: &[String]) -> String {
        if tokens.len() > 0 { tokens[0].clone() } else { "".to_string() }
    }

    pub fn parse_key(&self, key: &str) -> Result<u64, std::num::ParseIntError> {
        key.parse::<u64>()
    }
}
