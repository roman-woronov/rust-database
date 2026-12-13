use crate::lexer::Token;

#[derive(Debug)]
enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd(usize), //end index
}
#[derive(Debug)]
pub enum Statement {
    Select { keys: Vec<String> },
}

struct Parser {
    statements: Vec<Statement>,
}

impl Parser {
    fn new() -> Parser {
        Parser { statements: vec![] }
    }

    fn translate(tokens: Vec<Token>) -> Result<Vec<Statement>, ParseError> {
        let mut statements: Vec<Statement> = Vec::new();

        for (idx, token) in tokens.iter().enumerate() {
            match token {
                Token::SELECT => match tokens.get(idx + 1) {
                    Some(Token::Ident(name)) => {
                        statements.push(Statement::Select {
                            keys: vec![name.to_string()],
                        });
                    }
                    _ => return Err(ParseError::UnexpectedEnd(idx)),
                },
                Token::INSERT => {}
                Token::UPDATE => {}
                Token::DELETE => {}
                Token::Ident(_) => {}
                Token::Number(_) => {}
            }
        }
        Ok(statements)
    }
}
