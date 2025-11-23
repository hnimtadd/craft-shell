pub struct ShLex;

impl ShLex {
    pub fn new() -> Self {
        ShLex {}
    }

    pub fn split(&self, input: &str) -> Vec<String> {
        input.trim().split_whitespace().map(|s| s.to_string()).collect()
    }
}
