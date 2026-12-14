use crate::lexer::Token;
use crate::lexer::Token::Ident;
use crate::parser::ParseError::{UnexpectedEnd, UnexpectedToken};
use std::iter::Peekable;
use std::vec::IntoIter;

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd(Token),
    EmptyInput,
}
#[derive(Debug)]
pub enum Statement {
    Select {
        table: String,
        keys: Vec<String>,
    },
    Insert {
        table: String,
        key: String,
        value: String,
    },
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

    fn error_at(&self, i: usize) -> ParseError {
        if let Some(token) = self.tokens.get(i) {
            return UnexpectedToken(token.clone());
        }
        match self.tokens.last() {
            Some(last) => UnexpectedEnd(last.clone()),
            None => ParseError::EmptyInput,
        }
    }
    fn op_select(&mut self) -> Result<Statement, ParseError> {
        let mut i = 1;
        let mut idents: Vec<String> = Vec::new();

        while let Some(Token::Ident(name)) = self.tokens.get(i) {
            idents.push(name.clone());
            i += 1;
        }
        if idents.is_empty() {
            return Err(self.error_at(i));
        }

        if self.tokens.get(i) != Some(&Token::FROM) {
            return Err(self.error_at(i));
        }
        i += 1;

        let Some(Token::Ident(table_name)) = self.tokens.get(i) else {
            return Err(self.error_at(i));
        };
        i += 1;

        if let Some(token) = self.tokens.get(i) {
            return Err(UnexpectedToken(token.clone()));
        }

        Ok(Statement::Select {
            table: table_name.clone(),
            keys: idents,
        })
    }

    fn op_insert(&mut self) -> Result<Statement, ParseError> {
        if self.tokens.get(1) != Some(&Token::INTO) {
            return Err(self.error_at(1));
        }

        let Some(Ident(table)) = self.tokens.get(2) else {
            return Err(self.error_at(2));
        };

        let Some(Ident(key)) = self.tokens.get(3) else {
            return Err(self.error_at(3));
        };

        let value = match self.tokens.get(4) {
            Some(Ident(str)) => str.clone(),
            Some(Token::Number(num)) => num.to_string(),
            _ => return Err(self.error_at(4)),
        };

        if let Some(token) = self.tokens.get(5) {
            return Err(UnexpectedToken(token.clone()));
        }

        Ok(Statement::Insert {
            table: table.clone(),
            key: key.clone(),
            value,
        })
    }

    pub(crate) fn translate(&mut self) -> Result<Statement, ParseError> {
        match self.tokens.get(0) {
            Some(token) => match token {
                Token::SELECT => return self.op_select(),
                Token::INSERT => return self.op_insert(),
                Token::UPDATE => {}
                Token::DELETE => {}
                _ => return Err(ParseError::UnexpectedToken(token.clone())),
            },
            None => return Err(ParseError::EmptyInput),
        }

        Err(UnexpectedEnd(self.tokens[self.pos].clone()))
    }
}
