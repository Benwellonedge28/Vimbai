//! `kg/m³`, `person-hour`, `m/s^2` and the references kept in records.

use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::identity::{UnitDefinitionId, UnitId};
use crate::registry::UnitRegistry;
use crate::UnitError;

/// Nobody writes a longer one, so a longer one is not read.
const LONGEST: usize = 200;
const MOST_PARTS: usize = 16;

impl UnitRegistry {
    /// Reads a unit as somebody wrote it. A stroke divides by the one part after it, so `kg/m/s` and `kg/m*s` are different.
    pub fn read(&self, text: &str, budget: &mut WorkBudget) -> Result<Unit, UnitError> {
        let wrong = || UnitError::InvalidExpression(text.to_owned());
        if text.len() > LONGEST {
            return Err(UnitError::InvalidExpression("a very long text".into()));
        }
        // `fl oz`, `si/gram` and `kg CO2e` have a blank or a stroke in them and are one unit
        match self.find(text, budget) {
            Ok(unit) => return Ok(Unit::single(unit)),
            Err(UnitError::UnknownUnit(_)) => {}
            Err(error) => return Err(error),
        }
        let mut all = Unit::number();
        let (mut rest, mut sign, mut parts) = (text.trim(), 1, 0);
        loop {
            let end = rest.find(['/', '*', '\u{b7}', '\u{d7}']);
            let part = rest[..end.unwrap_or(rest.len())].trim();
            parts += 1;
            if part.is_empty() || parts > MOST_PARTS {
                return Err(wrong());
            }
            // `1/s`: only the first part may be the number one
            if !(part == "1" && parts == 1) {
                let (name, power) = self.power(part, budget)?;
                let unit = Unit::single(self.find(name, budget)?);
                let power = power.checked_mul(sign).ok_or(UnitError::InvalidExponent)?;
                all = all.with(&unit, power, budget)?;
            }
            let Some(end) = end else {
                break;
            };
            sign = if rest[end..].starts_with('/') { -1 } else { 1 };
            let after = rest[end..].chars().next().map_or(0, char::len_utf8);
            rest = &rest[end + after..];
        }
        if all.terms().next().is_none() {
            return Err(wrong());
        }
        Ok(all)
    }

    /// `m^2`, `m²`, `s⁻¹`, and `m2` when no unit has that sign.
    fn power<'a>(
        &self,
        part: &'a str,
        budget: &mut WorkBudget,
    ) -> Result<(&'a str, i8), UnitError> {
        let raised = |name: &'a str, power: &str| match power.parse::<i8>() {
            Ok(power) if power != 0 => Ok((name.trim_end(), power)),
            _ => Err(UnitError::InvalidExponent),
        };
        if let Some((name, power)) = part.split_once('^') {
            return raised(name, power);
        }
        let high = |one: char| match one {
            '\u{b9}' => Some('1'),
            '\u{b2}' => Some('2'),
            '\u{b3}' => Some('3'),
            '\u{2070}' => Some('0'),
            '\u{2074}'..='\u{2079}' => char::from_digit(u32::from(one) - 0x2070, 10),
            '\u{207b}' => Some('-'),
            _ => None,
        };
        let name = part.trim_end_matches(|one| high(one).is_some());
        if name.len() < part.len() {
            let power: String = part[name.len()..].chars().filter_map(high).collect();
            return raised(name, &power);
        }
        if let Some(name) = part.strip_suffix(['2', '3']) {
            if self.find(part, budget).is_err() {
                return raised(name, &part[name.len()..]);
            }
        }
        Ok((part, 1))
    }

    /// Reads what [`Unit::reference`] wrote.
    pub fn read_reference(&self, text: &str, budget: &mut WorkBudget) -> Result<Unit, UnitError> {
        let wrong = || UnitError::InvalidExpression(text.to_owned());
        let mut all = Unit::number();
        for part in text.split_whitespace() {
            let (id, power) = part.split_once('^').unwrap_or((part, "1"));
            let (unit, edition) = id.split_once('@').ok_or_else(wrong)?;
            let edition = edition.parse().map_err(|_| wrong())?;
            let id = UnitDefinitionId::new(UnitId::parse(unit)?, edition)?;
            let unit = Unit::single(self.by_definition(&id, budget)?);
            let power = power.parse().map_err(|_| UnitError::InvalidExponent)?;
            all = all.with(&unit, power, budget)?;
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;
    use crate::tests::budget;

    fn read(text: &str) -> Result<Unit, UnitError> {
        bundled().read(text, &mut budget())
    }

    #[test]
    fn units_are_read_as_people_write_them() {
        for (text, shown) in [
            ("kg", "kg"),
            ("m/s", "m/s"),
            ("m/s^2", "m/s^2"),
            ("kg/m\u{b3}", "kg/m^3"),
            ("m2", "m^2"),
            ("m\u{b2}", "m^2"),
            ("s\u{207b}\u{b9}", "1/s"),
            ("1/s", "1/s"),
            ("t/ha", "t/ha"),
            ("mg/L", "mg/L"),
            ("person-hour", "person-hour"),
            ("t*km", "t*km"),
            ("t\u{b7}km", "t*km"),
            ("kgCO2e/kWh", "kgCO2e/kWh"),
            ("kilograms/hectare", "kg/ha"),
            ("fl oz", "ambiguous"),
        ] {
            match read(text) {
                Ok(unit) => assert_eq!(unit.to_string(), shown, "{text}"),
                Err(error) => assert_eq!(error.code(), format!("unit.{shown}"), "{text}"),
            }
        }
    }

    #[test]
    fn the_order_of_the_parts_does_not_matter() {
        assert_eq!(read("t*km"), read("km*t"));
        assert_ne!(read("kg/m/s"), read("kg/m*s"));
        assert_eq!(read("m*m"), read("m^2"));
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        for text in [
            "", "/", "kg/", "/s", "1", "kg//m", "m^0", "m^x", "m^200", "kg/1", "2 m", "kg)",
        ] {
            assert!(read(text).is_err(), "{text}");
        }
        assert!(read(&"m*".repeat(500)).is_err());
        assert!(read(&format!("{}m", "m*".repeat(20))).is_err());
    }

    #[test]
    fn a_reference_is_read_back_and_keeps_the_edition() {
        let unit = read("kg/m^3").expect("a unit");
        assert_eq!(unit.reference(), "si/kilogram@1 si/metre@1^-3");
        let again = |text: &str| bundled().read_reference(text, &mut budget());
        assert_eq!(again(&unit.reference()), Ok(unit));
        assert!(matches!(
            again("si/kilogram@2"),
            Err(UnitError::UnknownEdition(_))
        ));
        assert!(again("si/kilogram").is_err());
        assert_eq!(again(""), Ok(Unit::number()));
    }
}
