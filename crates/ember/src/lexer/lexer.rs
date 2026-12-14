use super::error::LexError;
use super::util::Conversion;
use super::var_scope::VariableScope;
use super::keyword::Keyword;
use super::number::Number;
use super::operator::Operator;
use super::punctuation::Punctuation;
use super::extensions::{CharsExtension, StringExtension};

#[derive(PartialEq, Debug)]
pub enum Token {
    NUMBER(Number),
    OPERATOR(Operator),
    INITIALIZER(VariableScope),
    PUNCTUATION(Punctuation),
    KEYWORD(Keyword),
    IDENTIFIER(String),
}

#[derive(PartialEq, Debug)]
pub struct SpannedToken {
    pub token: Token,
    pub start: usize,
    pub end: usize,
}

pub fn lex(chars: &[char]) -> Result<Vec<SpannedToken>, LexError> {
    let mut tokens: Vec<SpannedToken> = Vec::new();

    let mut i: usize = 0;
    while let Some(c) = chars.get(i) {
        if c.is_whitespace() {
            i += 1;
            continue;
        };

        let start = i;

        let token =
        if c.is_alphabetic() {
            chars.get_word(&mut i).to_token()
        } else if c.is_ascii_digit() {
            Token::NUMBER(chars.get_number(&mut i)?)
        } else if let Some(op) = chars.get_operator(&mut i) {
            Token::OPERATOR(op)
        } else if let Some(punc) = Punctuation::from_symbol(&c.to_string()) {
            // Otherr functions automatically move 'i' this one doesn't
            i += 1;
            Token::PUNCTUATION(punc)
        } else {
            return Err(LexError::UnexpectedCharacter { found: *c, position: i });
        };

        tokens.push(SpannedToken { token, start, end: i });
    };

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_str(string: &str) -> Result<Vec<Token>, LexError> {
        let chars: Vec<char> = string.chars().collect();
        Ok(lex(&chars)?.into_iter().map(|t| t.token).collect())
    }

    #[test]
    fn simple_expression() {
        assert_eq!(lex_str("1 + 5"), Ok(vec![
            Token::NUMBER(Number::INT(1)), 
            Token::OPERATOR(Operator::PLUS), 
            Token::NUMBER(Number::INT(5))
        ]));
    }

    #[test]
    fn scoped_statement() {
        assert_eq!(lex_str("{ local x = 1 && y; }"), Ok(vec![
            Token::PUNCTUATION(Punctuation::LSCOPE),
            Token::INITIALIZER(VariableScope::LOCAL),
            Token::IDENTIFIER("x".to_string()),
            Token::OPERATOR(Operator::SET),
            Token::NUMBER(Number::INT(1)),
            Token::OPERATOR(Operator::AND),
            Token::IDENTIFIER("y".to_string()),
            Token::PUNCTUATION(Punctuation::SEMI),
            Token::PUNCTUATION(Punctuation::RSCOPE),
        ]));
    }

    #[test]
    fn float() {
        assert_eq!(lex_str("local x = 1.5; line y = 40"), Ok(vec![
            Token::INITIALIZER(VariableScope::LOCAL),
            Token::IDENTIFIER("x".to_string()),
            Token::OPERATOR(Operator::SET),
            Token::NUMBER(Number::FLOAT(1.5)),
            Token::PUNCTUATION(Punctuation::SEMI),
            Token::INITIALIZER(VariableScope::LINE),
            Token::IDENTIFIER("y".to_string()),
            Token::OPERATOR(Operator::SET),
            Token::NUMBER(Number::INT(40)),
        ]))
    }

    #[test]
    fn unexpected_character() {
        assert_eq!(
            lex_str("1 @ 2"),
            Err(LexError::UnexpectedCharacter { found: '@', position: 2 })
        );
    }

    #[test]
    fn spans() {
        let chars: Vec<char> = "ab && 1.50;".chars().collect();
        let spans: Vec<(usize, usize)> = lex(&chars)
            .unwrap()
            .iter()
            .map(|t| (t.start, t.end))
            .collect();

        assert_eq!(spans, vec![(0, 2), (3, 5), (6, 10), (10, 11)]);
    }
}