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
        Ok(AST::Pipeline { commands: commands })
    }
    pub fn parse_simple_command(&mut self) -> Result<AST, std::io::Error> {
        let mut words = vec![];
        let mut redirects = vec![];
        loop {
            let Some(token) = self.peek() else { break };
            match token {
                Token::Word(s) | Token::SingleQuote(s) | Token::DoubleQuote(s) => {
                    words.push(s.clone());
                    self.advance();
                }
                Token::RedirectIn => {
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        kind: RedirectKind::Input,
                        target,
                    });
                }
                Token::RedirectOut => {
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        kind: RedirectKind::Output,
                        target,
                    });
                }
                Token::RedirectAppend => {
                    self.advance();
                    let target = self.expected_word("redirect target")?;
                    redirects.push(Redirect {
                        kind: RedirectKind::Append,
                        target,
                    });
                }
                _ => break,
            }
        }
        if words.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "expected command name",
            ));
        }

        let name = words.remove(0);
        let args = words;

        Ok(AST::SimpleCommand {
            name,
            args,
            redirects,
        })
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
        match self.peek() {
            Some(Token::Word(s)) => {
                let word = s.clone();
                self.advance();
                Ok(word)
            }
            Some(Token::SingleQuote(s)) | Some(Token::DoubleQuote(s)) => {
                let word = s.clone();
                self.advance();
                Ok(word)
            }
            Some(_) => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("Expected word for {}", context),
            )),
            None => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "UnexpectedEof",
            )),
        }
    }
}
// AST Nodes
#[derive(Debug)]
pub enum AST {
    SimpleCommand {
        name: String,
        args: Vec<String>,
        #[allow(unused)]
        redirects: Vec<Redirect>,
    },
    #[allow(unused)]
    Pipeline { commands: Vec<AST> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Redirect {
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
            Token::Word("hello".to_string()),
            Token::Word("world".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        // Parser wraps everything in Pipeline
        match ast {
            AST::Pipeline { commands } => {
                assert_eq!(commands.len(), 1);
                match &commands[0] {
                    AST::SimpleCommand { name, args, .. } => {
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
            Token::Word("hello".to_string()),
            Token::Pipe,
            Token::Word("grep".to_string()),
            Token::Word("h".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AST::Pipeline { commands } => {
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
            Token::Word("hello".to_string()),
            Token::RedirectOut,
            Token::Word("output.txt".to_string()),
        ];

        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        // Parser wraps everything in Pipeline
        match ast {
            AST::Pipeline { commands } => {
                assert_eq!(commands.len(), 1);
                match &commands[0] {
                    AST::SimpleCommand {
                        name,
                        args,
                        redirects,
                    } => {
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
}
