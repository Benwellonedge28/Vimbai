//! Classifying by dimension: membership is evaluated by effective date and catalogue identity. An ambiguous mapping is not
//! put in a default bucket, and a record with no classification keeps none.

use super::Value;

pub fn classify(memberships: &[(&str, u32, &str, &str)], on: &str) -> Result<Value, String> {
    let live: Vec<_> = memberships
        .iter()
        .filter(|(_, _, from, until)| *from <= on && on < *until)
        .collect();
    match live.as_slice() {
        [] => Ok(Value::Unassigned),
        [(id, edition, _, _)] => Ok(Value::Assigned {
            id: (*id).into(),
            edition: *edition,
        }),
        _ => Err("The record belongs to more than one member at that date.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguity_is_not_a_default() {
        assert_eq!(
            classify(&[("C2", 1, "2027-01-01", "2028-01-01")], "2027-06-01").unwrap(),
            Value::Assigned {
                id: "C2".into(),
                edition: 1
            }
        );
        assert_eq!(classify(&[], "2027-06-01").unwrap(), Value::Unassigned);
        assert!(classify(
            &[
                ("C2", 1, "2027-01-01", "2028-01-01"),
                ("C3", 1, "2027-01-01", "2028-01-01")
            ],
            "2027-06-01"
        )
        .is_err());
    }
}
