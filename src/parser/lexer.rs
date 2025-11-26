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
    RedirectOut(Option<u8>), // >
    #[allow(unused)]
    RedirectIn(Option<u8>), // <
    #[allow(unused)]
    RedirectAppend(Option<u8>), //>>
    #[allow(unused)]
    Whitespace,
}

impl Token {
    /// Extract the string value from a token (for commands)
    /// This removes the quote context - useful for command execution
    #[allow(unused)]
    pub fn as_string(&self) -> String {
        match self {
            Token::Whitespace => " ".to_string(),
            Token::Word(s) => s.clone(),
            Token::SingleQuote(s) => s.clone(),
            Token::DoubleQuote(s) => s.clone(),
            Token::Pipe => "|".to_string(),
            Token::RedirectOut(_) => ">".to_string(),
            Token::RedirectIn(_) => "<".to_string(),
            Token::RedirectAppend(_) => ">>".to_string(),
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
                            tokens.push(Token::Whitespace);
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
                            let mut fd = None;
                            if !current_token.is_empty() {
                                // if current_token is a number, then it might be a fd
                                if let Ok(val) = current_token.parse::<u8>() {
                                    fd = Some(val);
                                    current_token = String::new();
                                } else {
                                    tokens.push(Token::Word(current_token));
                                    current_token = String::new();
                                }
                            }
                            // Check for >>
                            if chars.peek() == Some(&'>') {
                                chars.next();
                                tokens.push(Token::RedirectAppend(fd));
                            } else {
                                tokens.push(Token::RedirectOut(fd));
                            }
                        }
                        _ => current_token.push(ch),
                    }
                }
                LESS => match state {
                    State::Normal => {
                        let mut fd = None;
                        if !current_token.is_empty() {
                            // if current_token is a number, then it might be a fd
                            if let Ok(val) = current_token.parse::<u8>() {
                                fd = Some(val);
                            } else {
                                tokens.push(Token::Word(current_token));
                            }
                            current_token = String::new();
                        }
                        tokens.push(Token::RedirectIn(fd));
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
            tokens.push(Token::Whitespace);
        }

        // Remove trailing whitespace
        if let Some(Token::Whitespace) = tokens.last() {
            tokens.pop();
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
                Token::Whitespace,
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
                Token::Whitespace,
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
                Token::Whitespace,
                Token::SingleQuote("single".to_string()),
                Token::Whitespace,
                Token::DoubleQuote("double".to_string()),
                Token::Whitespace,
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
                Token::Whitespace,
                Token::SingleQuote("hello world".to_string()),
                Token::Whitespace,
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
                Token::Whitespace,
                Token::DoubleQuote(r#"hello"world"#.to_string())
            ]
        );
    }

    // ===== Redirect Tests =====

    #[test]
    fn test_redirect_out_default() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo hello > output.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string()),
                Token::Whitespace,
                Token::RedirectOut(None), // Default fd (1)
                Token::Whitespace,
                Token::Word("output.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_out_explicit_stdout() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo hello 1> output.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string()),
                Token::Whitespace,
                Token::RedirectOut(Some(1)), // Explicit fd 1
                Token::Whitespace,
                Token::Word("output.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_out_stderr() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cat nonexistent 2> errors.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cat".to_string()),
                Token::Whitespace,
                Token::Word("nonexistent".to_string()),
                Token::Whitespace,
                Token::RedirectOut(Some(2)), // Explicit fd 2
                Token::Whitespace,
                Token::Word("errors.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_out_no_space() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo hello>output.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string()),
                Token::RedirectOut(None),
                Token::Word("output.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_out_fd_no_space() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cmd 2>errors.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cmd".to_string()),
                Token::Whitespace,
                Token::RedirectOut(Some(2)),
                Token::Word("errors.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_in_default() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cat < input.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cat".to_string()),
                Token::Whitespace,
                Token::RedirectIn(None), // Default fd (0)
                Token::Whitespace,
                Token::Word("input.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_in_explicit() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cat 0< input.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cat".to_string()),
                Token::Whitespace,
                Token::RedirectIn(Some(0)), // Explicit fd 0
                Token::Whitespace,
                Token::Word("input.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_append_default() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo hello >> log.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string()),
                Token::Whitespace,
                Token::RedirectAppend(None), // Default fd (1)
                Token::Whitespace,
                Token::Word("log.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_append_stderr() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cmd 2>> errors.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cmd".to_string()),
                Token::Whitespace,
                Token::RedirectAppend(Some(2)), // Explicit fd 2
                Token::Whitespace,
                Token::Word("errors.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_to_fd() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cmd 2>&1");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cmd".to_string()),
                Token::Whitespace,
                Token::RedirectOut(Some(2)),   // fd 2
                Token::Word("&1".to_string())  // Target is &1 (parser will handle)
            ]
        );
    }

    #[test]
    fn test_multiple_redirects() {
        let lexer = ShLex::new();
        let tokens = lexer.split("cmd > out.txt 2> err.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("cmd".to_string()),
                Token::Whitespace,
                Token::RedirectOut(None),
                Token::Whitespace,
                Token::Word("out.txt".to_string()),
                Token::Whitespace,
                Token::RedirectOut(Some(2)),
                Token::Whitespace,
                Token::Word("err.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_with_quotes() {
        let lexer = ShLex::new();
        let tokens = lexer.split(r#"echo hello > "my file.txt""#);
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string()),
                Token::Whitespace,
                Token::RedirectOut(None),
                Token::Whitespace,
                Token::DoubleQuote("my file.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_combined_input_output() {
        let lexer = ShLex::new();
        let tokens = lexer.split("sort < input.txt > output.txt");
        assert_eq!(
            tokens,
            vec![
                Token::Word("sort".to_string()),
                Token::Whitespace,
                Token::RedirectIn(None),
                Token::Whitespace,
                Token::Word("input.txt".to_string()),
                Token::Whitespace,
                Token::RedirectOut(None),
                Token::Whitespace,
                Token::Word("output.txt".to_string())
            ]
        );
    }

    #[test]
    fn test_redirect_before_command() {
        let lexer = ShLex::new();
        let tokens = lexer.split("> output.txt echo hello");
        assert_eq!(
            tokens,
            vec![
                Token::RedirectOut(None),
                Token::Whitespace,
                Token::Word("output.txt".to_string()),
                Token::Whitespace,
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string())
            ]
        );
    }

    #[test]
    fn test_number_not_followed_by_redirect() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo 123 hello");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::Word("123".to_string()),
                Token::Whitespace,
                Token::Word("hello".to_string())
            ]
        );
    }

    #[test]
    fn test_double_quotes_without_space() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo \"Hello, world!\"\"another\"");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::DoubleQuote("Hello, world!".to_string()),
                Token::DoubleQuote("another".to_string())
            ]
        );
    }

    #[test]
    fn test_mixed_quotes_without_space() {
        let lexer = ShLex::new();
        let tokens = lexer.split("echo 'single''another' \"double\"\"something\" word");
        assert_eq!(
            tokens,
            vec![
                Token::Word("echo".to_string()),
                Token::Whitespace,
                Token::SingleQuote("single".to_string()),
                Token::SingleQuote("another".to_string()),
                Token::Whitespace,
                Token::DoubleQuote("double".to_string()),
                Token::DoubleQuote("something".to_string()),
                Token::Whitespace,
                Token::Word("word".to_string())
            ]
        );
    }
}
