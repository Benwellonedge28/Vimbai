//! Report definitions: a provider can supply a validated layout and how its lines map to Accounting's classes. It
//! never supplies the figures: those always come from the ledger.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::Money;

pub struct Layout {
    pub lines: Vec<(String, Vec<String>)>,
}

/// Check every mapped class exists and no class is counted on two lines.
pub fn validate(layout: &Layout, known_classes: &BTreeSet<&str>) -> Result<(), String> {
    let mut used = BTreeSet::new();
    for (line, classes) in &layout.lines {
        for class in classes {
            if !known_classes.contains(class.as_str()) {
                return Err(format!(
                    "{line} maps to {class}, which is not a class here."
                ));
            }
            if !used.insert(class.clone()) {
                return Err(format!("{class} is counted on more than one line."));
            }
        }
    }
    Ok(())
}

/// Fill a validated layout from ledger balances.
pub fn render(layout: &Layout, balances: &BTreeMap<&str, Money>) -> Vec<(String, Money)> {
    layout
        .lines
        .iter()
        .map(|(line, classes)| {
            (
                line.clone(),
                classes.iter().fold(Money::zero(), |sum, class| {
                    sum.plus(balances.get(class.as_str()).unwrap_or(&Money::zero()))
                }),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_maps_classes_once_and_takes_figures_from_the_ledger() {
        let known = BTreeSet::from(["cash", "bank", "revenue"]);
        let layout = Layout {
            lines: vec![("Cash and bank".into(), vec!["cash".into(), "bank".into()])],
        };
        validate(&layout, &known).unwrap();
        let balances = BTreeMap::from([
            ("cash", Money::parse("5").unwrap()),
            ("bank", Money::parse("7").unwrap()),
        ]);
        assert_eq!(render(&layout, &balances)[0].1, Money::parse("12").unwrap());
        let twice = Layout {
            lines: vec![
                ("A".into(), vec!["cash".into()]),
                ("B".into(), vec!["cash".into()]),
            ],
        };
        assert!(validate(&twice, &known).is_err());
    }
}
