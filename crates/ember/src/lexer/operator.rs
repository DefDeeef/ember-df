use super::util::Conversion;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Operator {
    PLUS,
    MINUS,
    TIMES,
    POW,
    NOT,
    AND,
    OR,  
    SET,
}

impl Conversion for Operator {
    const TABLE: &'static [(&'static str, Self)] = &[
        // MATH
        ("+", Operator::PLUS),
        ("-", Operator::MINUS),
        ("*", Operator::TIMES),
        ("^", Operator::POW),
        // CONDITIONS
        ("!", Operator::NOT),
        ("&&", Operator::AND),
        ("||", Operator::OR),
        // OTHER
        ("=", Operator::SET),
    ];
}