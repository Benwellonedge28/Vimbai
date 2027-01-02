//! Consolidation scope: access to each member is checked on its own, and restricted coverage is shown without revealing
//! anything about the member the reader cannot see.

pub fn coverage<'a>(members: &[&'a str], readable: impl Fn(&str) -> bool) -> (Vec<&'a str>, usize) {
    let visible: Vec<&str> = members
        .iter()
        .filter(|member| readable(member))
        .copied()
        .collect();
    let restricted = members.len() - visible.len();
    (visible, restricted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restricted_member_is_counted_not_named() {
        let (visible, restricted) = coverage(&["a", "b", "c"], |member| member != "b");
        assert_eq!(visible, vec!["a", "c"]);
        assert_eq!(restricted, 1);
    }
}
