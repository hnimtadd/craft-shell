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
const BACKSLASH: char = '\\';

impl ShLex {
    pub fn new() -> Self {
        ShLex {}
    }

    pub fn split(&self, input: &str) -> Vec<String> {
        let mut tokens = Vec::<String>::new();
        let mut current_token = String::new();
        let mut state = State::Normal;

        let mut chars = input.trim().chars().peekable();
        loop {
            let Some(ch) = chars.next() else {
                break;
            };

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
                BACKSLASH => {
                    let Some(next_char) = chars.next() else {
                        panic!("TODO: Handle single escape");
                    };
                    match state {
                        State::Normal => {
                            current_token.push(next_char);
                        }
                        State::DoubleQuote => match next_char {
                            '"' | '\\' => {
                                current_token.push(next_char);
                            }
                            _ => {
                                current_token.push(ch);
                                current_token.push(next_char);
                            }
                        },
                        _ => {
                            current_token.push(ch);
                            current_token.push(next_char);
                        }
                    }
                }
                WHITE_SPACE => {
                    match state {
                        State::Normal => {
                            // In normal state, whitespace separates tokens
                            if !current_token.is_empty() {
                                tokens.push(current_token);
                                current_token = String::new();
                            }
                        }
                        _ => {
                            // Inside quotes, whitespace, escape is part of the token
                            current_token.push(ch);
                        }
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
