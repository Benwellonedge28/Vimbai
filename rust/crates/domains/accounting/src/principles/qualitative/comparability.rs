//! Comparability: two report cuts are compared only when their basis, currency and scope agree, and a legitimate
//! difference is disclosed rather than hidden.

pub struct Cut {
    pub basis: String,
    pub currency: String,
    pub scope: String,
}

pub fn differences(a: &Cut, b: &Cut) -> Vec<String> {
    let mut found = Vec::new();
    if a.basis != b.basis {
        found.push(format!("basis {} and {}", a.basis, b.basis));
    }
    if a.currency != b.currency {
        found.push(format!("currency {} and {}", a.currency, b.currency));
    }
    if a.scope != b.scope {
        found.push(format!("scope {} and {}", a.scope, b.scope));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differences_are_listed_not_hidden() {
        let a = Cut {
            basis: "accrual".into(),
            currency: "USD".into(),
            scope: "group".into(),
        };
        let b = Cut {
            basis: "accrual".into(),
            currency: "ZWG".into(),
            scope: "group".into(),
        };
        assert_eq!(
            differences(&a, &b),
            vec!["currency USD and ZWG".to_string()]
        );
    }
}
