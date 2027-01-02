//! Components: each part keeps its own id and life. Replacing one takes out the replaced part only, and the whole
//! asset's history stays.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub id: String,
    pub life_periods: u32,
    pub carrying: Money,
    pub derecognised: bool,
}

pub fn replace(
    components: &mut Vec<Component>,
    replaced: &str,
    new: Component,
) -> Result<Money, String> {
    let old = components
        .iter_mut()
        .find(|component| component.id == replaced && !component.derecognised)
        .ok_or_else(|| format!("{replaced} is not an active component."))?;
    old.derecognised = true;
    let removed = old.carrying.clone();
    components.push(new);
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_a_roof_keeps_the_building_history() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut components = vec![
            Component {
                id: "structure".into(),
                life_periods: 50,
                carrying: money("900"),
                derecognised: false,
            },
            Component {
                id: "roof".into(),
                life_periods: 20,
                carrying: money("40"),
                derecognised: false,
            },
        ];
        let removed = replace(
            &mut components,
            "roof",
            Component {
                id: "roof-2".into(),
                life_periods: 20,
                carrying: money("70"),
                derecognised: false,
            },
        )
        .unwrap();
        assert_eq!(removed, money("40"));
        assert_eq!(components.len(), 3);
        assert!(components[1].derecognised);
    }
}
