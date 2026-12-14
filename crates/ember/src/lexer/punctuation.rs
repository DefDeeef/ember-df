use super::util::Conversion;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Punctuation {
    LPARAM,
    RPARAM,
    LSCOPE,
    RSCOPE,
    SEMI,
}

impl Conversion for Punctuation {
    const TABLE: &'static [(&'static str, Self)] = &[
        (";", Punctuation::SEMI),
        ("{", Punctuation::LSCOPE),
        ("}", Punctuation::RSCOPE),
        ("(", Punctuation::LPARAM),
        (")", Punctuation::RPARAM),
    ];
}
