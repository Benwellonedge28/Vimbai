//! A subsidiary ledger's member (a customer, a supplier, a staff member) by its own id in its own ledger. One control account holds
//! many members, so an account number never stands for one of them.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemberReference {
    pub ledger: String,
    pub member: String,
    pub control_account: String,
}

impl MemberReference {
    pub fn new(ledger: &str, member: &str, control_account: &str) -> Self {
        Self {
            ledger: ledger.to_owned(),
            member: member.to_owned(),
            control_account: control_account.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_customers_of_one_control_account_are_two_members() {
        let one = MemberReference::new("customers", "acme", "1100");
        let two = MemberReference::new("customers", "zenith", "1100");
        assert_eq!(one.control_account, two.control_account);
        assert_ne!(one, two);
    }
}
