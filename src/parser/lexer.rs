pub struct ShLex;

#[derive(PartialEq)]
enum State {
    Normal,
    SingleQuote,
    DoubleQuote,
    Escape,
}
const SINGLE_QUOTE: char = '\'';
const DOUBLE_QUOTE: char = '"';
const WHITE_SPACE: char = ' ';
const BACKSLASH: char = '\\';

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
                            state = State::SingleQuote;
                        }
                        State::SingleQuote => {
                            state = State::Normal;
                        }
                        _ => {
                            // Inside other context, treat single quote as literal
                            current_token.push(ch);
                        }
                    }
                }
                DOUBLE_QUOTE => {
                    match state {
                        State::Normal => {
                            state = State::DoubleQuote;
                        }
                        State::DoubleQuote => {
                            state = State::Normal;
                        }
                        _ => {
                            // Inside other context, treat double quote as literal
                            current_token.push(ch);
                        }
                    }
                }
                BACKSLASH => match state {
                    State::Normal => {
                        state = State::Escape;
                    }
                    _ => {
                        current_token.push(ch);
                    }
                },
                WHITE_SPACE => {
                    match state {
                        State::Normal => {
                            // In normal state, whitespace separates tokens
                            if !current_token.is_empty() {
                                tokens.push(current_token);
                                current_token = String::new();
                            }
                        }
                        State::Escape => {
                            current_token.push(ch);
                            state = State::Normal;
                        }
                        _ => {
                            // Inside quotes, whitespace, escape is part of the token
                            current_token.push(ch);
                        }
                    }
                }
                _ => {
                    if state == State::Escape {
                        state = State::Normal;
                    }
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

