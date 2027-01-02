//! A match is kept only while both rows and the policy are unchanged; equal amounts are not enough to keep it.

pub fn still_holds(rows_unchanged: bool, policy_unchanged: bool) -> bool {
    rows_unchanged && policy_unchanged
}
