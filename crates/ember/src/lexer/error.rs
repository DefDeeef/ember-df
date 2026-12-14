#[derive(Debug, PartialEq, thiserror::Error)]
pub enum LexError {
    #[error("unexpected character '{found}' at {position}")]
    UnexpectedCharacter { found: char, position: usize },

    #[error("invalid number '{text}' at {position}")]
    InvalidNumber { text: String, position: usize },
}