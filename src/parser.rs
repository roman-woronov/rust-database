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
    Select { keys: Vec<String> },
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
            return Err(ParseError::EmptyInput);
        }
        Ok(Statement::Select { keys: idents })
    }

    pub(crate) fn translate(&mut self) -> Result<Statement, ParseError> {
        match self.tokens.get(0) {
            Some(token) => match token {
                Token::SELECT => return self.op_select(),
                Token::INSERT => {}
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
