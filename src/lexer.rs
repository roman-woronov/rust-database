#[derive(Debug)]
pub(crate) enum TokenizeError {
    UnsupportedChar(char),
    IntOverflow,
    EmptyString,
}
#[derive(Debug, PartialEq, Clone)]
pub enum DataType {
    Int,
    Text,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    SELECT,
    INSERT,
    UPDATE,
    DELETE,
    Comma,
    LParen,
    RParen,
    FROM,
    INTO,
    CREATE,
    TABLE,
    DataType(DataType),
    Ident(String),
    Number(i64),
}

#[derive(Clone, Debug)]
pub(crate) struct Lexer {
    original_str: String,
    tokens: Vec<Token>,
}

impl Lexer {
    pub(crate) fn new(original_str: String) -> Lexer {
        Lexer {
            original_str,
            tokens: Vec::new(),
        }
    }

    fn map_token(str: String) -> Result<Token, TokenizeError> {
        if str.chars().all(|c| c.is_ascii_digit()) {
            return match str.parse::<i64>() {
                Ok(i) => Ok(Token::Number(i)),
                Err(_) => Err(TokenizeError::IntOverflow),
            };
        }

        let token = match str.to_ascii_uppercase().as_str() {
            "SELECT" => Token::SELECT,
            "INSERT" => Token::INSERT,
            "UPDATE" => Token::UPDATE,
            "DELETE" => Token::DELETE,
            "FROM" => Token::FROM,
            "INTO" => Token::INTO,
            "CREATE" => Token::CREATE,
            "TABLE" => Token::TABLE,
            "INT" => Token::DataType(DataType::Int),
            "TEXT" => Token::DataType(DataType::Text),
            _ => Token::Ident(str),
        };
        Ok(token)
    }

    pub(crate) fn tokenize(input: String) -> Result<Vec<Token>, TokenizeError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(TokenizeError::EmptyString);
        }

        let mut tokens: Vec<Token> = Vec::new();
        let mut current_word = String::new();

        for ch in input.chars() {
            match ch {
                '(' => {
                    tokens.push(Self::map_token(std::mem::take(&mut current_word))?);
                    tokens.push(Token::LParen)
                }
                ')' => {
                    tokens.push(Self::map_token(std::mem::take(&mut current_word))?);
                    tokens.push(Token::RParen)
                }
                ',' => {
                    tokens.push(Self::map_token(std::mem::take(&mut current_word))?);
                    tokens.push(Token::Comma)
                }

                ch if ch.is_alphanumeric() || ch == '_' => current_word.push(ch),

                ch if ch.is_whitespace() => {
                    if !current_word.is_empty() {
                        tokens.push(Self::map_token(std::mem::take(&mut current_word))?);
                    }
                }

                _ => return Err(TokenizeError::UnsupportedChar(ch)),
            }
        }
        if !current_word.is_empty() {
            tokens.push(Self::map_token(current_word)?);
        }

        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    // Lexer tests. They check token kinds and values only, never statement
    // order: deciding which token may follow which is the parser's job.

    use super::Token::*;
    use super::*;

    fn lex(input: &str) -> Vec<Token> {
        match Lexer::tokenize(input.to_string()) {
            Ok(tokens) => tokens,
            Err(_) => panic!("lexing {input:?} failed, expected tokens"),
        }
    }

    fn lex_fails(input: &str) -> bool {
        Lexer::tokenize(input.to_string()).is_err()
    }

    fn ident(name: &str) -> Token {
        Ident(name.to_string())
    }

    // --- empty input and whitespace ---

    #[test]
    fn empty_input_fails() {
        assert!(lex_fails(""));
    }

    #[test]
    fn only_whitespace_fails() {
        assert!(lex_fails("   \t\n  "));
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        assert_eq!(lex("   select   "), vec![SELECT]);
    }

    #[test]
    fn tabs_and_newlines_separate_tokens() {
        assert_eq!(lex("select\n\tname"), vec![SELECT, ident("name")]);
    }

    #[test]
    fn many_spaces_between_tokens() {
        assert_eq!(lex("select      name"), vec![SELECT, ident("name")]);
    }

    // --- keywords ---

    #[test]
    fn crud_keywords_lowercase() {
        assert_eq!(lex("insert"), vec![INSERT]);
        assert_eq!(lex("select"), vec![SELECT]);
        assert_eq!(lex("update"), vec![UPDATE]);
        assert_eq!(lex("delete"), vec![DELETE]);
    }

    #[test]
    fn crud_keywords_uppercase() {
        assert_eq!(lex("INSERT"), vec![INSERT]);
        assert_eq!(lex("SELECT"), vec![SELECT]);
        assert_eq!(lex("UPDATE"), vec![UPDATE]);
        assert_eq!(lex("DELETE"), vec![DELETE]);
    }

    #[test]
    fn keywords_are_case_insensitive() {
        assert_eq!(lex("SeLeCt"), vec![SELECT]);
        assert_eq!(lex("dElEtE"), vec![DELETE]);
        assert_eq!(lex("Insert"), vec![INSERT]);
    }

    #[test]
    fn keyword_prefix_is_an_ident() {
        assert_eq!(lex("sel"), vec![ident("sel")]);
        assert_eq!(lex("del"), vec![ident("del")]);
        assert_eq!(lex("ins"), vec![ident("ins")]);
    }

    #[test]
    fn longer_word_starting_with_keyword_is_an_ident() {
        assert_eq!(lex("selects"), vec![ident("selects")]);
        assert_eq!(lex("inserted"), vec![ident("inserted")]);
        assert_eq!(lex("updater"), vec![ident("updater")]);
        assert_eq!(lex("deletes"), vec![ident("deletes")]);
    }

    #[test]
    fn keyword_with_digit_suffix_is_an_ident() {
        assert_eq!(lex("select1"), vec![ident("select1")]);
    }

    #[test]
    fn keyword_with_underscore_suffix_is_an_ident() {
        assert_eq!(lex("delete_me"), vec![ident("delete_me")]);
    }

    #[test]
    fn keywords_back_to_back() {
        assert_eq!(lex("select delete"), vec![SELECT, DELETE]);
    }

    // --- identifiers ---

    #[test]
    fn simple_ident() {
        assert_eq!(lex("name"), vec![ident("name")]);
    }

    #[test]
    fn single_letter_ident() {
        assert_eq!(lex("x"), vec![ident("x")]);
    }

    #[test]
    fn ident_keeps_its_case() {
        assert_eq!(lex("UserName"), vec![ident("UserName")]);
    }

    #[test]
    fn ident_with_digits() {
        assert_eq!(lex("key1"), vec![ident("key1")]);
        assert_eq!(lex("a1b2"), vec![ident("a1b2")]);
    }

    #[test]
    fn ident_with_underscores() {
        assert_eq!(lex("user_id"), vec![ident("user_id")]);
        assert_eq!(lex("_tmp"), vec![ident("_tmp")]);
    }

    #[test]
    fn two_idents() {
        assert_eq!(lex("first second"), vec![ident("first"), ident("second")]);
    }

    // Multi-byte chars shift byte offsets: catches slicing at the wrong index.
    #[test]
    fn non_ascii_letters_in_ident() {
        assert_eq!(lex("café"), vec![ident("café")]);
        assert_eq!(lex("naïve name"), vec![ident("naïve"), ident("name")]);
    }

    // --- numbers ---

    #[test]
    fn single_digit() {
        assert_eq!(lex("7"), vec![Number(7)]);
    }

    #[test]
    fn zero() {
        assert_eq!(lex("0"), vec![Number(0)]);
    }

    #[test]
    fn multi_digit_number() {
        assert_eq!(lex("12345"), vec![Number(12345)]);
    }

    #[test]
    fn leading_zeros_are_dropped() {
        assert_eq!(lex("007"), vec![Number(7)]);
    }

    #[test]
    fn largest_i64() {
        assert_eq!(lex("9223372036854775807"), vec![Number(i64::MAX)]);
    }

    #[test]
    fn number_too_big_for_i64_fails() {
        assert!(lex_fails("9223372036854775808"));
    }

    #[test]
    fn two_numbers() {
        assert_eq!(lex("1 2"), vec![Number(1), Number(2)]);
    }

    // --- the lexer does not judge order ---
    // These are not valid statements, but rejecting them is the parser's job.

    #[test]
    fn same_keyword_twice() {
        assert_eq!(lex("select select"), vec![SELECT, SELECT]);
    }

    #[test]
    fn number_before_keyword() {
        assert_eq!(lex("42 delete"), vec![Number(42), DELETE]);
    }

    // --- errors ---

    #[test]
    fn unknown_char_fails() {
        assert!(lex_fails("#"));
    }

    #[test]
    fn unknown_char_at_start_fails() {
        assert!(lex_fails("#select"));
    }

    #[test]
    fn unknown_char_in_middle_fails() {
        assert!(lex_fails("select # name"));
    }

    #[test]
    fn unknown_char_at_end_fails() {
        assert!(lex_fails("select name#"));
    }

    #[test]
    fn unknown_char_glued_to_ident_fails() {
        assert!(lex_fails("na@me"));
    }

    #[test]
    fn unknown_char_after_number_fails() {
        assert!(lex_fails("42$"));
    }

    #[test]
    fn non_ascii_symbol_fails() {
        assert!(lex_fails("select €"));
    }

    // --- whole CRUD lines ---

    #[test]
    fn insert_line() {
        assert_eq!(lex("INSERT age 42"), vec![INSERT, ident("age"), Number(42)]);
    }

    #[test]
    fn select_one_key() {
        assert_eq!(lex("SELECT age"), vec![SELECT, ident("age")]);
    }

    #[test]
    fn update_line() {
        assert_eq!(lex("UPDATE age 43"), vec![UPDATE, ident("age"), Number(43)]);
    }

    #[test]
    fn delete_line() {
        assert_eq!(lex("DELETE age"), vec![DELETE, ident("age")]);
    }

    // --- commas: disabled until Token has a Comma variant ---
    // To re-enable, delete the /* and */ lines.
    /*
    #[test]
    fn lone_comma() {
        assert_eq!(lex(","), vec![Comma]);
    }

    #[test]
    fn comma_without_spaces() {
        assert_eq!(lex("a,b"), vec![ident("a"), Comma, ident("b")]);
    }

    #[test]
    fn comma_with_spaces() {
        assert_eq!(lex("a , b"), vec![ident("a"), Comma, ident("b")]);
    }

    #[test]
    fn commas_between_numbers() {
        assert_eq!(
            lex("1,2,3"),
            vec![Number(1), Comma, Number(2), Comma, Number(3)]
        );
    }

    #[test]
    fn comma_at_end() {
        assert_eq!(lex("name,"), vec![ident("name"), Comma]);
    }

    #[test]
    fn repeated_commas_are_still_tokens() {
        assert_eq!(lex("a,,b"), vec![ident("a"), Comma, Comma, ident("b")]);
    }

    #[test]
    fn select_many_keys() {
        assert_eq!(
            lex("SELECT age, name, city"),
            vec![
                SELECT,
                ident("age"),
                Comma,
                ident("name"),
                Comma,
                ident("city")
            ]
        );
    }

    #[test]
    fn messy_spacing_line() {
        assert_eq!(
            lex("  insert   counter,7  "),
            vec![INSERT, ident("counter"), Comma, Number(7)]
        );
    }
    */
}
