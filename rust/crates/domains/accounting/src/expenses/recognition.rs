//! Recognising an expense: the service period, the chart accounts and the supporting evidence are qualified before an
//! intent is formed. An expense is not assumed paid when it is entered.

pub struct Qualified<'a> {
    pub service_period: &'a str,
    pub account: &'a str,
    pub evidence: &'a str,
    pub paid: bool,
}

pub fn qualify<'a>(
    service_period: Option<&'a str>,
    account: Option<&'a str>,
    evidence: Option<&'a str>,
) -> Result<Qualified<'a>, String> {
    Ok(Qualified {
        service_period: service_period.ok_or("The service period is missing.")?,
        account: account.ok_or("The account is not resolved.")?,
        evidence: evidence.ok_or("There is no supporting evidence.")?,
        paid: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_is_not_payment() {
        let qualified = qualify(Some("2027-01"), Some("acc-610"), Some("receipt-4")).unwrap();
        assert!(!qualified.paid);
        assert!(qualify(None, Some("acc-610"), Some("receipt-4")).is_err());
    }
}
