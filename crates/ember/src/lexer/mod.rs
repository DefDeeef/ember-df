mod lexer;
mod util;
mod extensions;
mod error;

mod keyword;
mod number;
mod operator;
mod punctuation;
mod var_scope;

pub use lexer::{lex, Token, SpannedToken};

pub use keyword::Keyword;
pub use number::Number;
pub use operator::Operator;
pub use punctuation::Punctuation;
pub use var_scope::VariableScope;
pub use error::LexError;
