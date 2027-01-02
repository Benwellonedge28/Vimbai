//! Two equal lines in an original need two mirror lines. Lines are counted, not merged.

use std::collections::BTreeMap;

use crate::model::line::Line;

fn counts(lines: &[Line], mirrored: bool) -> BTreeMap<(String, String, String, String), usize> {
    let mut out = BTreeMap::new();
    for one in lines {
        let (debit, credit) = if mirrored {
            (&one.credit, &one.debit)
        } else {
            (&one.debit, &one.credit)
        };
        *out.entry((
            one.account.to_string(),
            one.currency.clone(),
            debit.to_fixed(6),
            credit.to_fixed(6),
        ))
        .or_insert(0) += 1;
    }
    out
}

pub fn same_multiplicity(original: &[Line], mirror: &[Line]) -> bool {
    counts(original, false) == counts(mirror, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn two_equal_lines_need_two_mirrors() {
        let original = [
            line("1", "cash", "5", "0"),
            line("2", "cash", "5", "0"),
            line("3", "sales", "0", "10"),
        ];
        let one_mirror = [line("1", "cash", "0", "5"), line("3", "sales", "10", "0")];
        let two_mirrors = [
            line("1", "cash", "0", "5"),
            line("2", "cash", "0", "5"),
            line("3", "sales", "10", "0"),
        ];
        assert!(!same_multiplicity(&original, &one_mirror));
        assert!(same_multiplicity(&original, &two_mirrors));
    }
}
