use crate::parser::lexer::Token;

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }
    pub fn parse(&mut self) -> Result<AST, std::io::Error> {
        self.parse_pipeline()
    }

    pub fn parse_pipeline(&mut self) -> Result<AST, std::io::Error> {
        let mut commands = vec![self.parse_simple_command()?];

        while let Some(Token::Pipe) = self.peek() {
            self.advance();
            commands.push(self.parse_simple_command()?);
        }
        Ok(AST::Pipeline(PipelineCommand { commands }))
    }
    pub fn parse_simple_command(&mut self) -> Result<AST, std::io::Error> {
        let mut words = vec![];
        let mut redirects = vec![];
        let mut current_word = String::new();
        let mut had_whitespace = false;

        loop {
            let Some(token) = self.peek() else { break };
            match token {
                Token::Word(s) | Token::SingleQuote(s) | Token::DoubleQuote(s) => {
                    // If we had whitespace before this token, start a new word
                    if had_whitespace && !current_word.is_empty() {
                        words.push(current_word.clone());
                        current_word.clear();
                    }
                    // Append to current word (merging adjacent tokens without whitespace)
                    current_word.push_str(s);
                    had_whitespace = false;
                    self.advance();
                }
                Token::Whitespace => {
                    // Mark that we saw whitespace (separator between arguments)
                    had_whitespace = true;
                    self.advance();
                }
                Token::RedirectIn(fd) => {
                    // Flush current word before processing redirect
                    if !current_word.is_empty() {
                        words.push(current_word.clone());
                        current_word.clear();
                    }
                    had_whitespace = false;

                    let fd = if let Some(fd) = fd { *fd } else { 0 };
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        fd,
                        kind: RedirectKind::Input,
                        target,
                    });
                }
                Token::RedirectOut(fd) => {
                    // Flush current word before processing redirect
                    if !current_word.is_empty() {
                        words.push(current_word.clone());
                        current_word.clear();
                    }
                    had_whitespace = false;

                    let fd = if let Some(fd) = fd { *fd } else { 1 };
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        fd,
                        kind: RedirectKind::Output,
                        target,
                    });
                }
                Token::RedirectAppend(fd) => {
                    // Flush current word before processing redirect
                    if !current_word.is_empty() {
                        words.push(current_word.clone());
                        current_word.clear();
                    }
                    had_whitespace = false;

                    let fd = if let Some(fd) = fd { *fd } else { 1 };
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        fd,
                        kind: RedirectKind::Append,
                        target,
                    });
                }
                _ => break,
            }
        }

        // Don't forget to flush the last word
        if !current_word.is_empty() {
            words.push(current_word);
        }

        if words.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "expected command name",
            ));
        }

        let name = words.remove(0);
        let args = words;

        Ok(AST::SimpleCommand(SimpleCommand {
            name,
            args,
            redirects,
        }))
    }

    /// Peek at current token without consuming
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    /// Advance to next token
    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    fn expected_word(&mut self, context: &str) -> Result<String, std::io::Error> {
        loop {
            match self.peek() {
                Some(Token::Whitespace) => {
                    self.advance();
                    continue;
                }
                Some(Token::Word(s)) => {
                    let word = s.clone();
                    self.advance();
                    return Ok(word);
                }
                Some(Token::SingleQuote(s)) | Some(Token::DoubleQuote(s)) => {
                    let word = s.clone();
                    self.advance();
                    return Ok(word);
                }
                Some(_) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Expected word for {}", context),
                    ))
                }
                None => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "UnexpectedEof",
                    ))
                }
            }
        }
    }
}
// AST Nodes
#[derive(Debug)]
pub enum AST {
    SimpleCommand(SimpleCommand),
    Pipeline(PipelineCommand),
}

#[derive(Debug)]
pub struct SimpleCommand {
    pub name: String,
    pub args: Vec<String>,
    pub redirects: Vec<Redirect>,
}

#[derive(Debug)]
pub struct PipelineCommand {
    pub commands: Vec<AST>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Redirect {
    pub fd: u8,
    pub kind: RedirectKind,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RedirectKind {
    Output, // >
    Input,  // <
    Append, // >>
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::lexer::Token;

    #[test]
    fn test_simple_command() {
        // echo hello world
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Whitespace,
            Token::Word("hello".to_string()),
            Token::Whitespace,
            Token::Word("world".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        // Parser wraps everything in Pipeline
        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                assert_eq!(commands.len(), 1);
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand {
                        name,
                        args,
                        redirects: _,
                    }) => {
                        assert_eq!(name, "echo");
                        assert_eq!(args, &vec!["hello".to_string(), "world".to_string()]);
                    }
                    _ => panic!("Expected SimpleCommand inside Pipeline"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_pipeline() {
        // echo hello | grep h
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Whitespace,
            Token::Word("hello".to_string()),
            Token::Whitespace,
            Token::Pipe,
            Token::Whitespace,
            Token::Word("grep".to_string()),
            Token::Whitespace,
            Token::Word("h".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                assert_eq!(commands.len(), 2);
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect() {
        // echo hello > output.txt
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Whitespace,
            Token::Word("hello".to_string()),
            Token::Whitespace,
            Token::RedirectOut(None),
            Token::Whitespace,
            Token::Word("output.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        // Parser wraps everything in Pipeline
        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                assert_eq!(commands.len(), 1);
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand {
                        name,
                        args,
                        redirects,
                    }) => {
                        assert_eq!(name, "echo");
                        assert_eq!(args, &vec!["hello".to_string()]);
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].target, "output.txt");
                    }
                    _ => panic!("Expected SimpleCommand inside Pipeline"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    // ===== Redirect Parser Tests =====

    #[test]
    fn test_redirect_out_default_fd() {
        // echo hello > output.txt
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Word("hello".to_string()),
            Token::RedirectOut(None), // Should default to fd 1
            Token::Word("output.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                assert_eq!(commands.len(), 1);
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].fd, 1); // Default stdout
                        assert_eq!(redirects[0].kind, RedirectKind::Output);
                        assert_eq!(redirects[0].target, "output.txt");
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_out_explicit_stdout() {
        // echo hello 1> output.txt
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Word("hello".to_string()),
            Token::RedirectOut(Some(1)),
            Token::Word("output.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                    assert_eq!(redirects.len(), 1);
                    assert_eq!(redirects[0].fd, 1);
                    assert_eq!(redirects[0].kind, RedirectKind::Output);
                    assert_eq!(redirects[0].target, "output.txt");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_out_stderr() {
        // cat nonexistent 2> errors.txt
        let tokens = vec![
            Token::Word("cat".to_string()),
            Token::Word("nonexistent".to_string()),
            Token::RedirectOut(Some(2)),
            Token::Word("errors.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].fd, 2); // Stderr
                        assert_eq!(redirects[0].kind, RedirectKind::Output);
                        assert_eq!(redirects[0].target, "errors.txt");
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_in_default_fd() {
        // cat < input.txt
        let tokens = vec![
            Token::Word("cat".to_string()),
            Token::RedirectIn(None), // Should default to fd 0
            Token::Word("input.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].fd, 0); // Default stdin
                        assert_eq!(redirects[0].kind, RedirectKind::Input);
                        assert_eq!(redirects[0].target, "input.txt");
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_in_explicit() {
        // cat 0< input.txt
        let tokens = vec![
            Token::Word("cat".to_string()),
            Token::RedirectIn(Some(0)),
            Token::Word("input.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                    assert_eq!(redirects.len(), 1);
                    assert_eq!(redirects[0].fd, 0);
                    assert_eq!(redirects[0].kind, RedirectKind::Input);
                    assert_eq!(redirects[0].target, "input.txt");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_append_default() {
        // echo hello >> log.txt
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Word("hello".to_string()),
            Token::RedirectAppend(None), // Should default to fd 1
            Token::Word("log.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                    assert_eq!(redirects.len(), 1);
                    assert_eq!(redirects[0].fd, 1);
                    assert_eq!(redirects[0].kind, RedirectKind::Append);
                    assert_eq!(redirects[0].target, "log.txt");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_append_stderr() {
        // cmd 2>> errors.txt
        let tokens = vec![
            Token::Word("cmd".to_string()),
            Token::RedirectAppend(Some(2)),
            Token::Word("errors.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                    assert_eq!(redirects.len(), 1);
                    assert_eq!(redirects[0].fd, 2);
                    assert_eq!(redirects[0].kind, RedirectKind::Append);
                    assert_eq!(redirects[0].target, "errors.txt");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_to_fd() {
        // cmd 2>&1 (redirect stderr to stdout)
        let tokens = vec![
            Token::Word("cmd".to_string()),
            Token::RedirectOut(Some(2)),
            Token::Word("&1".to_string()), // Target is &1
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].fd, 2);
                        assert_eq!(redirects[0].kind, RedirectKind::Output);
                        assert_eq!(redirects[0].target, "&1"); // Parser stores as-is
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_multiple_redirects() {
        // cmd > out.txt 2> err.txt
        let tokens = vec![
            Token::Word("cmd".to_string()),
            Token::RedirectOut(None),
            Token::Word("out.txt".to_string()),
            Token::RedirectOut(Some(2)),
            Token::Word("err.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 2);
                        // First redirect: stdout to out.txt
                        assert_eq!(redirects[0].fd, 1);
                        assert_eq!(redirects[0].kind, RedirectKind::Output);
                        assert_eq!(redirects[0].target, "out.txt");
                        // Second redirect: stderr to err.txt
                        assert_eq!(redirects[1].fd, 2);
                        assert_eq!(redirects[1].kind, RedirectKind::Output);
                        assert_eq!(redirects[1].target, "err.txt");
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_with_quotes() {
        // echo hello > "my file.txt"
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Word("hello".to_string()),
            Token::RedirectOut(None),
            Token::DoubleQuote("my file.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                        assert_eq!(redirects.len(), 1);
                        assert_eq!(redirects[0].target, "my file.txt"); // Quotes removed
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_combined_input_output() {
        // sort < input.txt > output.txt
        let tokens = vec![
            Token::Word("sort".to_string()),
            Token::RedirectIn(None),
            Token::Word("input.txt".to_string()),
            Token::RedirectOut(None),
            Token::Word("output.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                match &commands[0] {
                    AST::SimpleCommand(SimpleCommand {
                        name, redirects, ..
                    }) => {
                        assert_eq!(name, "sort");
                        assert_eq!(redirects.len(), 2);
                        // First: input redirect
                        assert_eq!(redirects[0].fd, 0);
                        assert_eq!(redirects[0].kind, RedirectKind::Input);
                        assert_eq!(redirects[0].target, "input.txt");
                        // Second: output redirect
                        assert_eq!(redirects[1].fd, 1);
                        assert_eq!(redirects[1].kind, RedirectKind::Output);
                        assert_eq!(redirects[1].target, "output.txt");
                    }
                    _ => panic!("Expected SimpleCommand"),
                }
            }
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_before_command() {
        // > output.txt echo hello
        let tokens = vec![
            Token::RedirectOut(None),
            Token::Whitespace,
            Token::Word("output.txt".to_string()),
            Token::Whitespace,
            Token::Word("echo".to_string()),
            Token::Whitespace,
            Token::Word("hello".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand {
                    name,
                    args,
                    redirects,
                }) => {
                    assert_eq!(name, "echo");
                    assert_eq!(args, &vec!["hello".to_string()]);
                    assert_eq!(redirects.len(), 1);
                    assert_eq!(redirects[0].target, "output.txt");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_complex_redirect_chain() {
        // cat file.txt 1> output.txt 2>&1
        let tokens = vec![
            Token::Word("cat".to_string()),
            Token::Word("file.txt".to_string()),
            Token::RedirectOut(Some(1)),
            Token::Word("output.txt".to_string()),
            Token::RedirectOut(Some(2)),
            Token::Word("&1".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline(PipelineCommand { commands }) => match &commands[0] {
                AST::SimpleCommand(SimpleCommand { redirects, .. }) => {
                    assert_eq!(redirects.len(), 2);
                    assert_eq!(redirects[0].fd, 1);
                    assert_eq!(redirects[0].target, "output.txt");
                    assert_eq!(redirects[1].fd, 2);
                    assert_eq!(redirects[1].target, "&1");
                }
                _ => panic!("Expected SimpleCommand"),
            },
            _ => panic!("Expected Pipeline"),
        }
    }

    #[test]
    fn test_redirect_missing_target() {
        // echo hello >
        let tokens = vec![
            Token::Word("echo".to_string()),
            Token::Word("hello".to_string()),
            Token::RedirectOut(None),
        ];

        let mut parser = Parser::new(tokens);
        let result = parser.parse();

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "UnexpectedEof");
    }
}
