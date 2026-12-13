//! Strict comparisons for enforcement using the platform's exact monetary representation.

use std::{cmp::Ordering, num::NonZeroUsize};

use serde_json::Value;
use vimbai_common::{money::measure_plain_decimal, Money};

use crate::operator::{Comparison, Operator};

#[derive(Clone, Copy)]
pub(crate) struct ExactComparison {
    pub(crate) decimal_field: bool,
    pub(crate) max_decimal_digits: NonZeroUsize,
}

impl ExactComparison {
    pub(crate) fn compare(self, operator: Operator, attribute: &Value, rule: &Value) -> Comparison {
        if operator.expects_nothing() {
            return matches_result(match operator {
                Operator::Exists => !attribute.is_null(),
                Operator::NotExists => attribute.is_null(),
                _ => unreachable!("only presence operators accept no value"),
            });
        }
        if attribute.is_null() {
            return Comparison::Missing;
        }
        match self.compare_values(operator, attribute, rule) {
            Some(result) => matches_result(result),
            None => Comparison::TypeMismatch {
                attribute: "incompatible or inexact attribute",
                rule: "incompatible or inexact rule operand",
            },
        }
    }

    fn compare_values(self, operator: Operator, attribute: &Value, rule: &Value) -> Option<bool> {
        if let Value::Array(values) = attribute {
            if values.is_empty() {
                return None;
            }
            let predicate = if operator == Operator::NotIn {
                Operator::In
            } else {
                operator
            };
            let mut matched = false;
            for value in values {
                // Reject nested inputs instead of recursing through an unbounded tree.
                if value.is_array() {
                    return None;
                }
                matched |= self.compare_scalar(predicate, value, rule)?;
            }
            return Some(if operator == Operator::NotIn {
                !matched
            } else {
                matched
            });
        }
        self.compare_scalar(operator, attribute, rule)
    }

    fn compare_scalar(self, operator: Operator, attribute: &Value, rule: &Value) -> Option<bool> {
        match operator {
            Operator::Eq | Operator::Ne => {
                let equal = self.equal(attribute, rule)?;
                Some(if operator == Operator::Eq {
                    equal
                } else {
                    !equal
                })
            }
            Operator::Gt | Operator::Gte | Operator::Lt | Operator::Lte => {
                let order = self.decimal(attribute)?.cmp(&self.decimal(rule)?);
                Some(match operator {
                    Operator::Gt => order.is_gt(),
                    Operator::Gte => order.is_ge(),
                    Operator::Lt => order.is_lt(),
                    Operator::Lte => order.is_le(),
                    _ => unreachable!("comparison operator already checked"),
                })
            }
            Operator::Between => {
                let [low, high] = rule.as_array()?.as_slice() else {
                    return None;
                };
                let value = self.decimal(attribute)?;
                let low = self.decimal(low)?;
                let high = self.decimal(high)?;
                Some(if low <= high {
                    low <= value && value <= high
                } else {
                    high <= value && value <= low
                })
            }
            Operator::In | Operator::NotIn => {
                let mut included = false;
                for candidate in rule.as_array()? {
                    included |= self.equal(attribute, candidate)?;
                }
                Some(if operator == Operator::In {
                    included
                } else {
                    !included
                })
            }
            Operator::Contains | Operator::StartsWith | Operator::EndsWith
                if !self.decimal_field =>
            {
                let attribute = attribute.as_str()?;
                let rule = rule.as_str()?;
                Some(match operator {
                    Operator::Contains => attribute.contains(rule),
                    Operator::StartsWith => attribute.starts_with(rule),
                    Operator::EndsWith => attribute.ends_with(rule),
                    _ => unreachable!("text operator already checked"),
                })
            }
            _ => None,
        }
    }

    fn equal(self, left: &Value, right: &Value) -> Option<bool> {
        if self.decimal_field || (left.is_number() && right.is_number()) {
            return self
                .decimal(left)
                .zip(self.decimal(right))
                .map(|(left, right)| left.cmp(&right) == Ordering::Equal);
        }
        match (left, right) {
            (Value::String(left), Value::String(right)) => Some(left == right),
            (Value::Bool(left), Value::Bool(right)) => Some(left == right),
            _ => None,
        }
    }

    fn decimal(self, value: &Value) -> Option<Money> {
        match value {
            Value::Number(number) if number.is_i64() || number.is_u64() => {
                self.parse_plain_decimal(&number.to_string())
            }
            Value::String(text) if self.decimal_field => self.parse_plain_decimal(text),
            // A JSON number already represented as a float may have lost digits at ingress.
            _ => None,
        }
    }

    fn parse_plain_decimal(self, value: &str) -> Option<Money> {
        measure_plain_decimal(value, self.max_decimal_digits).ok()?;
        Money::parse(value).ok()
    }
}

fn matches_result(result: bool) -> Comparison {
    if result {
        Comparison::Matched
    } else {
        Comparison::DidNotMatch
    }
}
