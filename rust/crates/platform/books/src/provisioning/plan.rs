//! The steps that set up a Book of a given type, in order. Every type starts the same way; the business types add
//! their own steps after.

use crate::foundation::book_type::BookTypeId;

pub fn steps(profile: BookTypeId) -> Vec<&'static str> {
    let mut steps = vec![
        "record_book",
        "record_owner",
        "chart_of_accounts",
        "settings",
    ];
    match profile {
        BookTypeId::Hustle | BookTypeId::SoleTrader | BookTypeId::Company => {
            steps.push("sales_documents")
        }
        BookTypeId::Household | BookTypeId::Community => steps.push("shared_budget"),
        BookTypeId::Personal => {}
    }
    if profile == BookTypeId::Company {
        steps.push("payroll");
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_records_the_book_and_owner_first() {
        for profile in BookTypeId::ALL {
            assert_eq!(&steps(profile)[..2], ["record_book", "record_owner"]);
        }
        assert!(steps(BookTypeId::Company).contains(&"payroll"));
        assert!(!steps(BookTypeId::Personal).contains(&"payroll"));
    }
}
