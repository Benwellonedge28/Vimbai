//! Spending after acquisition: spending that adds future benefit is capitalised, ordinary servicing is expensed, and a
//! replaced component is linked.

#[derive(Debug, PartialEq, Eq)]
pub enum Treatment {
    Capitalise { replaces: Option<String> },
    Expense,
}

pub fn treat(enhances_future_benefit: bool, replaces_component: Option<&str>) -> Treatment {
    if enhances_future_benefit || replaces_component.is_some() {
        Treatment::Capitalise {
            replaces: replaces_component.map(str::to_owned),
        }
    } else {
        Treatment::Expense
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servicing_is_an_expense() {
        assert_eq!(treat(false, None), Treatment::Expense);
        assert_eq!(
            treat(false, Some("roof")),
            Treatment::Capitalise {
                replaces: Some("roof".into())
            }
        );
    }
}
