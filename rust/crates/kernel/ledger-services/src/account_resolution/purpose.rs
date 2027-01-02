//! Why an account is needed, in the chart's own vocabulary of roles, with the policy revision that says what the role means. The
//! purpose is the engine's key; an account's name is the business's word and never decides where a posting goes.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Purpose {
    pub role: String,
    pub policy_revision: u32,
}

impl Purpose {
    pub fn new(role: &str, policy_revision: u32) -> Self {
        Self {
            role: role.trim().to_lowercase(),
            policy_revision,
        }
    }

    /// The words a roleless account of an older Book might carry for this purpose: the role with its underscores as spaces.
    pub fn as_words(&self) -> String {
        self.role.replace('_', " ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_purpose_is_read_the_same_however_it_is_cased() {
        assert_eq!(
            Purpose::new(" Depreciation_Expense ", 1),
            Purpose::new("depreciation_expense", 1)
        );
        assert_eq!(
            Purpose::new("depreciation_expense", 1).as_words(),
            "depreciation expense"
        );
    }
}
