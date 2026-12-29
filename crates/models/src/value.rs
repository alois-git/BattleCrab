//! Value types for columns SQLite stores in more than one storage class.

use sea_orm::sea_query;
use sea_orm::{DbErr, QueryResult, TryGetError, TryGetable, Value};

/// A number that may be stored as `INTEGER` or as `REAL`.
///
/// Some columns, such as `characters.curHp`, are declared as integers but hold fractions.
/// SQLite then stores `1234.5` as REAL and `1234.0` as INTEGER, and sqlx refuses to read an
/// INTEGER as `f64`. This type tries REAL first and then INTEGER.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct LooseF64(pub f64);

impl From<f64> for LooseF64 {
    fn from(v: f64) -> Self {
        Self(v)
    }
}

impl From<LooseF64> for f64 {
    fn from(v: LooseF64) -> Self {
        v.0
    }
}

impl From<LooseF64> for Value {
    /// Always writes REAL: a fractional value must survive the round trip, and
    /// SQLite narrows it back to INTEGER by itself when it is whole.
    fn from(v: LooseF64) -> Self {
        Value::Double(Some(v.0))
    }
}

impl TryGetable for LooseF64 {
    fn try_get_by<I: sea_orm::ColIdx>(res: &QueryResult, index: I) -> Result<Self, TryGetError> {
        match <f64 as TryGetable>::try_get_by(res, index) {
            Ok(v) => Ok(Self(v)),
            // A `Null` error means the column really is NULL; only a decode
            // failure is worth retrying as an integer.
            Err(TryGetError::Null(col)) => Err(TryGetError::Null(col)),
            Err(_) => <i64 as TryGetable>::try_get_by(res, index).map(|v| Self(v as f64)),
        }
    }
}

impl sea_query::ValueType for LooseF64 {
    fn try_from(v: Value) -> Result<Self, sea_query::ValueTypeErr> {
        match v {
            Value::Double(Some(v)) => Ok(Self(v)),
            Value::Float(Some(v)) => Ok(Self(v as f64)),
            Value::BigInt(Some(v)) => Ok(Self(v as f64)),
            Value::Int(Some(v)) => Ok(Self(f64::from(v))),
            _ => Err(sea_query::ValueTypeErr),
        }
    }

    fn type_name() -> String {
        stringify!(LooseF64).to_owned()
    }

    fn array_type() -> sea_query::ArrayType {
        sea_query::ArrayType::Double
    }

    fn column_type() -> sea_query::ColumnType {
        sea_query::ColumnType::Double
    }
}

impl sea_query::Nullable for LooseF64 {
    fn null() -> Value {
        Value::Double(None)
    }
}

impl TryFrom<LooseF64> for i64 {
    type Error = DbErr;

    fn try_from(v: LooseF64) -> Result<Self, Self::Error> {
        Ok(v.0 as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_both_ways() {
        assert_eq!(f64::from(LooseF64::from(1234.5)), 1234.5);
        assert_eq!(Value::from(LooseF64(1.0)), Value::Double(Some(1.0)));
    }

    /// The whole point: a whole number that SQLite filed as INTEGER must still
    /// arrive as a float.
    #[test]
    fn accepts_an_integer_value() {
        assert_eq!(
            <LooseF64 as sea_query::ValueType>::try_from(Value::BigInt(Some(1234))).unwrap(),
            LooseF64(1234.0)
        );
        assert_eq!(
            <LooseF64 as sea_query::ValueType>::try_from(Value::Double(Some(1234.5))).unwrap(),
            LooseF64(1234.5)
        );
    }
}
