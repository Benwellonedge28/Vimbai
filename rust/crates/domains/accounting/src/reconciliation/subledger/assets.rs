//! Fixed asset sub-ledger: movements in carrying value and disposals tie back to the original asset ids, component ids
//! and journal lines.

pub struct Movement {
    pub asset: String,
    pub component: String,
    pub journal_line: Option<String>,
}

pub fn untied(movements: &[Movement]) -> Vec<(&str, &str)> {
    movements
        .iter()
        .filter(|movement| movement.journal_line.is_none())
        .map(|movement| (movement.asset.as_str(), movement.component.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_movement_without_a_journal_line_is_untied() {
        let movements = vec![
            Movement {
                asset: "A1".into(),
                component: "roof".into(),
                journal_line: None,
            },
            Movement {
                asset: "A1".into(),
                component: "structure".into(),
                journal_line: Some("je-4/1".into()),
            },
        ];
        assert_eq!(untied(&movements), vec![("A1", "roof")]);
    }
}
