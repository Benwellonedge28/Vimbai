//! The units that are offered before anybody has typed anything.

const EVERYDAY: [&str; 40] = [
    "item", "pair", "dozen", "gross", "hundred", "thousand", "head", "kg", "g", "mg", "t", "lb",
    "oz", "ct", "ozt", "L", "mL", "m^3", "m", "cm", "mm", "km", "ft", "in", "m^2", "ha", "ac", "h",
    "d", "kWh", "bag", "sack", "box", "carton", "crate", "pallet", "bottle", "tin", "basket",
    "roll",
];

/// Ways to write units that small businesses use, the most common first.
pub fn everyday() -> &'static [&'static str] {
    &EVERYDAY
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::of;

    #[test]
    fn everything_offered_can_be_read_and_is_offered_once() {
        for text in everyday() {
            assert_eq!(of("1", text).unit().to_string(), *text);
            assert_eq!(everyday().iter().filter(|one| *one == text).count(), 1);
        }
    }
}
