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
const PIPE: char = '|';
const GREATER: char = '>';
const LESS: char = '<';

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Word(String),
    SingleQuote(String),
    DoubleQuote(String),

    // Operators (not yet implemented)
    #[allow(unused)]
    Pipe, // |
    #[allow(unused)]
    RedirectOut, // >
    #[allow(unused)]
    RedirectIn, // <
    #[allow(unused)]
    RedirectAppend, //>>
}

impl Token {
    /// Extract the string value from a token (for commands)
    /// This removes the quote context - useful for command execution
    #[allow(unused)]
    pub fn as_string(&self) -> String {
        match self {
            Token::Word(s) => s.clone(),
            Token::SingleQuote(s) => s.clone(),
            Token::DoubleQuote(s) => s.clone(),
            Token::Pipe => "|".to_string(),
            Token::RedirectOut => ">".to_string(),
            Token::RedirectIn => "<".to_string(),
            Token::RedirectAppend => ">>".to_string(),
        }
    }

    /// Check if this is a word-like token (not an operator)
    #[allow(dead_code)]
    pub fn is_word(&self) -> bool {
        matches!(
            self,
            Token::Word(_) | Token::SingleQuote(_) | Token::DoubleQuote(_)
        )
    }
}

impl ShLex {
    pub fn new() -> Self {
        ShLex {}
    }

    pub fn split(&self, input: &str) -> Vec<Token> {
        let mut tokens = Vec::<Token>::new();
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
                            // Push any pending word token
                            if !current_token.is_empty() {
                                tokens.push(Token::Word(current_token));
                                current_token = String::new();
                            }
                            state = State::SingleQuote;
                        }
                        State::SingleQuote => {
                            // End of single-quoted string
                            tokens.push(Token::SingleQuote(current_token));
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
                            // Push any pending word token
                            if !current_token.is_empty() {
                                tokens.push(Token::Word(current_token));
                                current_token = String::new();
                            }
                            state = State::DoubleQuote;
                        }
                        State::DoubleQuote => {
                            // End of double-quoted string
                            tokens.push(Token::DoubleQuote(current_token));
                            current_token = String::new();
                            state = State::Normal;
                        }
                        _ => {
                            // Inside single quotes, treat double quote as literal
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
                                tokens.push(Token::Word(current_token));
                                current_token = String::new();
                            }
                        }
                        _ => {
                            // Inside quotes, whitespace, escape is part of the token
                            current_token.push(ch);
                        }
                    }
                }
                PIPE => match state {
                    State::Normal => {
                        if !current_token.is_empty() {
                            tokens.push(Token::Word(current_token));
                            current_token = String::new();
                        }
                        tokens.push(Token::Pipe);
                    }
                    _ => current_token.push(ch),
                },
                GREATER => {
                    match state {
                        State::Normal => {
                            if !current_token.is_empty() {
                                tokens.push(Token::Word(current_token));
                                current_token = String::new();
                            }
                            // Check for >>
                            if chars.peek() == Some(&'>') {
                                chars.next();
                                tokens.push(Token::RedirectAppend);
                            } else {
                                tokens.push(Token::RedirectOut);
                            }
                        }
                        _ => current_token.push(ch),
                    }
                }
                LESS => match state {
                    State::Normal => {
                        if !current_token.is_empty() {
                            tokens.push(Token::Word(current_token));
                            current_token = String::new();
                        }
                        tokens.push(Token::RedirectIn);
                    }
                    _ => current_token.push(ch),
                },
                _ => {
                    current_token.push(ch);
                }
            }
        }
        if !current_token.is_empty() {
            tokens.push(Token::Word(current_token));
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
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::SingleQuote("Hello, world!".to_string())
            ]
        );
    }

    #[test]
    fn test_double_quotes() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo \"Hello, world!\"");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::DoubleQuote("Hello, world!".to_string())
            ]
        );
    }

    #[test]
    fn test_mixed_quotes() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo 'single' \"double\" word");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::SingleQuote("single".to_string()),
                Token::DoubleQuote("double".to_string()),
                Token::Word("word".to_string())
            ]
        );
    }

    #[test]
    fn test_quotes_with_spaces() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo 'hello world' \"foo bar\"");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::SingleQuote("hello world".to_string()),
                Token::DoubleQuote("foo bar".to_string())
            ]
        );
    }

    #[test]
    fn test_escape_sequences() {
        let lexer = ShLex::new();
        let tokens = lexer.split(r#"echo "hello\"world""#);
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::DoubleQuote(r#"hello"world"#.to_string())
            ]
        );
    }
}
