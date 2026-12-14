pub trait Conversion: Copy + PartialEq + 'static {
    const TABLE: &'static [(&'static str, Self)];

    fn from_symbol(symbol: &str) -> Option<Self> {
        Self::TABLE.iter()
            .find(|(s, _)| *s == symbol)
            .map(|(_, value)| *value)
    }

    fn to_symbol(self) -> &'static str {
        Self::TABLE.iter()
            .find(|(_, value)| *value == self)
            .map(|(s, _)| *s)
            .expect("value missing from TABLE")
    }
}