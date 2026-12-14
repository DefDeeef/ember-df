use super::util::Conversion;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum VariableScope {
    LINE,
    LOCAL,
    GLOBAL,
    SAVE
}

impl Conversion for VariableScope {
    const TABLE: &'static [(&'static str, Self)] = &[
        ("line", VariableScope::LINE),
        ("local", VariableScope::LOCAL),
        ("global", VariableScope::GLOBAL),
        ("save", VariableScope::SAVE),
    ];
}