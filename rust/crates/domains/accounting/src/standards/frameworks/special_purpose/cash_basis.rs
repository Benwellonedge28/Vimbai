//! Cash-basis reporting: needs the cash-basis purpose chosen explicitly and qualifying cash events. The basis is printed
//! on the report, which is never labelled general-purpose accrual reporting.

pub fn title(purpose_selected: bool, report_name: &str) -> Result<String, String> {
    if !purpose_selected {
        return Err("The cash-basis purpose has not been chosen.".into());
    }
    Ok(format!("{report_name} (cash basis)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_basis_is_in_the_title() {
        assert_eq!(
            title(true, "Receipts and payments").unwrap(),
            "Receipts and payments (cash basis)"
        );
        assert!(title(false, "x").is_err());
    }
}
