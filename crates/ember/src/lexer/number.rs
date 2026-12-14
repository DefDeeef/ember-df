use std::ops::{Add};

use self::Number::{INT, FLOAT};

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Number {
    INT(i64),
    FLOAT(f64),
}

impl Number {
    pub fn to_f64(self) -> f64 {
        match self {
            Number::INT(a) => a as f64,
            Number::FLOAT(a) => a
        }
    }
}

impl Add for Number {
    type Output = Number;

    fn add(self, rhs: Self) -> Number {
        match (self, rhs) {
            (INT(a), INT(b)) => INT(a + b),
            (a, b) => FLOAT(a.to_f64() + b.to_f64())
        }
    }
}