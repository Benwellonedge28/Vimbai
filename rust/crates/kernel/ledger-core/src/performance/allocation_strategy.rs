//! How lines are held in memory for checking. Whatever the layout, two lines with the same figures stay two lines, in the order
//! recorded; nothing is merged or sorted away.

use crate::model::entry::Entry;

/// The lines as held for checking: each one's id with its position.
pub fn held_lines(entry: &Entry) -> Vec<(usize, &str)> {
    let mut held = Vec::with_capacity(entry.lines.len());
    held.extend(
        entry
            .lines
            .iter()
            .enumerate()
            .map(|(at, one)| (at, one.id.as_str())),
    );
    held
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn two_lines_with_equal_figures_stay_two_in_order() {
        let one = entry(
            "b",
            "e",
            vec![
                line("L1", "cash", "5", "0"),
                line("L2", "cash", "5", "0"),
                line("3", "sales", "0", "10"),
            ],
        );
        assert_eq!(held_lines(&one), vec![(0, "L1"), (1, "L2"), (2, "3")]);
    }
}
