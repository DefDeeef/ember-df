use super::util::Conversion;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Keyword {
    RETURN,
    BREAK,
}

impl Conversion for Keyword {
    const TABLE: &'static [(&'static str, Self)] = &[
        ("return", Keyword::RETURN),
        ("break", Keyword::BREAK),
    ];
}