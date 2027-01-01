//! The comparison uses the mapping the subsidiary ledger recorded, at the chart edition chosen. A member mapped to another control
//! account is not counted under this one because its figure would fit.

use crate::subsidiary_ledgers::reader::Member;

pub fn misplaced<'a>(members: &'a [Member], control: &str, expected: &[&str]) -> Vec<&'a str> {
    members
        .iter()
        .filter(|member| {
            expected.contains(&member.id.as_str()) && member.control_account != control
        })
        .map(|member| member.id.as_str())
        .collect()
}
