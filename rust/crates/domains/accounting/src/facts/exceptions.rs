//! Exceptions: a blocked fact keeps its exact blocking cause and the scope of the reviewer who may clear it. Choosing a
//! class by hand never skips the checks the ledger always makes.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {
    pub fact_id: String,
    pub cause: String,
    pub reviewer_scope: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Clearance {
    Cleared { manual_class: String },
    NotYours,
}

pub fn clear(exception: &Exception, reviewer_scope: &str, manual_class: &str) -> Clearance {
    if reviewer_scope.starts_with(exception.reviewer_scope.as_str()) {
        Clearance::Cleared {
            manual_class: manual_class.to_owned(),
        }
    } else {
        Clearance::NotYours
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_reviewer_clears_an_exception() {
        let exception = Exception {
            fact_id: "f".into(),
            cause: "no class".into(),
            reviewer_scope: "book-b/finance".into(),
        };
        assert_eq!(
            clear(&exception, "book-b/sales", "income"),
            Clearance::NotYours
        );
        assert_eq!(
            clear(&exception, "book-b/finance", "income"),
            Clearance::Cleared {
                manual_class: "income".into()
            }
        );
        assert_eq!(exception.cause, "no class");
    }
}
