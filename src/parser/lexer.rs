pub struct ShLex;

#[derive(PartialEq)]
enum State {
    Normal,
    SingleQuote,
    DoubleQuote,
}
const SINGLE_QUOTE: char = '\'';
const DOUBLE_QUOTE: char = '"';
const WHITE_SPACE: char = ' ';

impl ShLex {
    pub fn new() -> Self {
        ShLex {}
    }

    pub fn split(&self, input: &str) -> Vec<String> {
        let mut tokens = Vec::<String>::new();
        let mut current_token = String::new();
        let mut state = State::Normal;

        for ch in input.trim().chars() {
            match ch {
                SINGLE_QUOTE => {
                    match state {
                        State::Normal => {
                            if !current_token.is_empty() {
                                tokens.push(current_token);
                            }
                            state = State::SingleQuote;
                            current_token = ch.to_string();
                        }
                        State::SingleQuote => {
                            current_token.push(ch);
                            tokens.push(current_token);
                            current_token = String::new();
                            state = State::Normal;
                        }
                        _ => {
                            // Inside double quotes, treat single quote as literal
                            current_token.push(ch);
                        }
                    }
                }
                DOUBLE_QUOTE => {
                    match state {
                        State::Normal => {
                            if !current_token.is_empty() {
                                tokens.push(current_token);
                            }
                            state = State::DoubleQuote;
                            current_token = ch.to_string();
                        }
                        State::DoubleQuote => {
                            current_token.push(ch);
                            tokens.push(current_token);
                            current_token = String::new();
                            state = State::Normal;
                        }
                        _ => {
                            // Inside single quotes, treat double quote as literal
                            current_token.push(ch);
                        }
                    }
                }
                WHITE_SPACE => {
                    if state == State::Normal {
                        // In normal state, whitespace separates tokens
                        if !current_token.is_empty() {
                            tokens.push(current_token);
                            current_token = String::new();
                        }
                    } else {
                        // Inside quotes, whitespace is part of the token
                        current_token.push(ch);
                    }
                }
                _ => {
                    current_token.push(ch);
                }
            }
        }
        if !current_token.is_empty() {
            tokens.push(current_token);
        }
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo 'Hello, world!'");
        assert_eq!(tokens, vec!["echo", "'Hello, world!'"]);
    }
}

