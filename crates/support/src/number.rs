//! Numbers that keep whether they were written as an integer or a decimal.

use std::fmt::{self, Display};

use crate::evaluation::{Eval, IntoEval};

/// A numeric setting such as a minimum or a step. PHP takes `int | float` here; keeping the two
/// apart means `100` renders as `100`, not `100.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    Integer(i64),
    Decimal(f64),
}

impl Number {
    pub fn as_f64(self) -> f64 {
        match self {
            Self::Integer(number) => number as f64,
            Self::Decimal(number) => number,
        }
    }
}

impl Display for Number {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(number) => number.fmt(formatter),
            Self::Decimal(number) => number.fmt(formatter),
        }
    }
}

impl From<i32> for Number {
    fn from(number: i32) -> Self {
        Self::Integer(number.into())
    }
}

impl From<i64> for Number {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}

impl From<f64> for Number {
    fn from(number: f64) -> Self {
        Self::Decimal(number)
    }
}

impl PartialEq<i64> for Number {
    fn eq(&self, other: &i64) -> bool {
        matches!(self, Self::Integer(number) if number == other)
    }
}

impl PartialEq<f64> for Number {
    fn eq(&self, other: &f64) -> bool {
        matches!(self, Self::Decimal(number) if number == other)
    }
}

pub struct IntegerLiteral;
pub struct DecimalLiteral;

/// Lets setters take `100` directly.
impl IntoEval<Number, IntegerLiteral> for i32 {
    fn into_eval(self) -> Eval<Number> {
        Eval::Value(self.into())
    }
}

/// Lets setters take `99.5` directly.
impl IntoEval<Number, DecimalLiteral> for f64 {
    fn into_eval(self) -> Eval<Number> {
        Eval::Value(self.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scope;

    fn eval<M>(number: impl IntoEval<Number, M>) -> Eval<Number> {
        number.into_eval()
    }

    #[tokio::test]
    async fn literals_and_closures_become_numbers() {
        let scope = Scope::new();

        assert_eq!(eval(100).evaluate(&scope).await.unwrap(), 100_i64);
        assert_eq!(eval(-10).evaluate(&scope).await.unwrap(), -10_i64);
        assert_eq!(eval(99.5).evaluate(&scope).await.unwrap(), 99.5);
        assert_eq!(eval(|| Number::from(999)).evaluate(&scope).await.unwrap(), 999_i64);
        assert_eq!(eval(Number::from(7)).evaluate(&scope).await.unwrap().to_string(), "7");
        assert_eq!(eval(0.5).evaluate(&scope).await.unwrap().to_string(), "0.5");
    }
}
