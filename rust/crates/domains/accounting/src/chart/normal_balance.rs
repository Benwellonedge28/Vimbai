//! Normal balance: the side an account normally sits on comes from its classification and whether it is an approved
//! contra account. An actual balance on the other side can still be valid and is shown as it is.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

pub fn normal(category: &str, contra: bool) -> Option<Side> {
    let side = match category {
        "asset" | "expense" => Side::Debit,
        "liability" | "equity" | "income" => Side::Credit,
        _ => return None,
    };
    Some(if contra {
        if side == Side::Debit {
            Side::Credit
        } else {
            Side::Debit
        }
    } else {
        side
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contra_accounts_flip_the_side() {
        assert_eq!(normal("asset", false), Some(Side::Debit));
        assert_eq!(normal("asset", true), Some(Side::Credit));
        assert_eq!(normal("mystery", false), None);
    }
}
