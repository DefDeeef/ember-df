use super::error::LexError;
use super::util::Conversion;
use super::lexer::Token;
use super::var_scope::VariableScope;
use super::keyword::Keyword;
use super::number::Number::{self, FLOAT, INT};
use super::operator::Operator;

pub trait StringExtension {
    fn to_token(&self) -> Token;
}

impl StringExtension for str {
    fn to_token(&self) -> Token {
        if let Some(var_scope) = VariableScope::from_symbol(self) {
            return Token::INITIALIZER(var_scope)
        }

        if let Some(keyword) = Keyword::from_symbol(self) {
            return Token::KEYWORD(keyword)
        }

        Token::IDENTIFIER(self.to_string())
    }
}

pub trait CharsExtension {
    fn get_word(&self, index: &mut usize) -> String;
    fn get_number(&self, from_index: &mut usize) -> Result<Number, LexError>;
    fn get_fn(&self, from_index: &mut usize, func: impl Fn(char) -> bool) -> String;
    fn get_operator(&self, from_index: &mut usize) -> Option<Operator>;
}

impl CharsExtension for [char] {
    fn get_fn(&self, from_index: &mut usize, func: impl Fn(char) -> bool) -> String {
        let word: String = self.iter()
            .skip(*from_index)
            .take_while(|c| func(**c))
            .collect();
        *from_index += word.chars().count();
        return word
    }

    fn get_word(&self, from_index: &mut usize) -> String {
       self.get_fn(from_index, |c| c.is_alphanumeric() || c == '_')
    }

    fn get_number(&self, from_index: &mut usize) -> Result<Number, LexError> {
        let start = *from_index;
        let mut digits = self.get_fn(from_index, |c| c.is_ascii_digit());
        
        let has_decimals = self.get(*from_index) == Some(&'.') && 
            self.get(*from_index + 1).is_some_and(|c| c.is_ascii_digit());
            
        if has_decimals {
            *from_index += 1; // skip the dot
            digits.push('.');
            digits.push_str(&self.get_fn(from_index, |c| c.is_ascii_digit()));
            return digits.parse().map(FLOAT).map_err(|_| LexError::InvalidNumber { text: digits.to_string(), position: start });
        }
        

        digits.parse().map(INT).map_err(|_| LexError::InvalidNumber { text: digits.to_string(), position: start })
    }

    fn get_operator(&self, from_index: &mut usize) -> Option<Operator> {
        let op: Option<Operator> = Operator::TABLE.iter()
            .filter(|(symbol, _)| {
                symbol.chars().enumerate().all(|(n, c)| self.get(*from_index + n) == Some(&c))
            })
            .max_by_key(|(symbol, _)| symbol.len())
            .map(|(_, op)| *op);
        
        if let Some(op) = op { 
            *from_index += op.to_symbol().len();
            return Some(op); 
        } 
        None
    }
}