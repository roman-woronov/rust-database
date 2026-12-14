use crate::lexer::Token;
use crate::lexer::Token::Ident;
use crate::parser::ParseError::{UnexpectedEnd, UnexpectedToken};
use std::iter::Peekable;
use std::vec::IntoIter;

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd(usize), //end index
    EmptyInput,
}
#[derive(Debug)]
pub enum Statement {
    Select { table: String, keys: Vec<String> },
    Insert { table: String, key: String, value: String },
}

#[derive(Debug, Clone)]
pub(crate) struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Parser {
        Parser { tokens, pos: 0 }
    }

    fn op_select(&mut self) -> Result<Statement, ParseError> {
        let mut i = 1;
        let mut idents: Vec<String> = Vec::new();

        while let Some(Token::Ident(name)) = self.tokens.get(i) {
            idents.push(name.clone());
            i += 1;
        }
        if idents.is_empty() {
            return match self.tokens.get(i) {
                Some(token) => Err(UnexpectedToken(token.clone())),
                None => Err(UnexpectedEnd(i)),
            };
        }
        Ok(Statement::Select { keys: idents })
    }
    fn op_insert(&mut self) -> Result<Statement, ParseError> {
        let mut key: String = "".to_string();
        let mut value: String = "".to_string();

        match self.tokens.get(1) {
            Some(k) => {
                key = match k {
                    Ident(str) => str.clone(),
                    _ => return Err(ParseError::UnexpectedToken(k.clone())),
                }
            }
            None => {
                return Err(ParseError::UnexpectedEnd(1));
            }
        }

        match self.tokens.get(2) {
            Some(v) => {
                value = match v {
                    Ident(str) => str.clone(),
                    Token::Number(num) => num.to_string(),
                    _ => return Err(ParseError::UnexpectedToken(v.clone())),
                }
            }
            None => return Err(UnexpectedEnd(2)),
        }

        Ok(Statement::Insert { key, value })
    }

    pub(crate) fn translate(&mut self) -> Result<Statement, ParseError> {
        match self.tokens.get(0) {
            Some(token) => match token {
                Token::SELECT => return self.op_select(),
                Token::INSERT => return self.op_insert(),
                Token::UPDATE => {}
                Token::DELETE => {}
                Token::Ident(name) => {}
                Token::Number(num) => {}
            },
            None => return Err(ParseError::EmptyInput),
        }

        Err(UnexpectedEnd(self.pos))
    }
}
