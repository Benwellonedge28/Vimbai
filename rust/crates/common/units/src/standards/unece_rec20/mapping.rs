//! Which code is which unit.

use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::registry::UnitRegistry;
use crate::UnitError;

/// The first code of a unit is the one that is written; the others are only read.
const CODES: &[(&str, &str)] = &[
    ("KGM", "kg"),
    ("GRM", "g"),
    ("MGM", "mg"),
    ("MC", "\u{b5}g"),
    ("TNE", "t"),
    ("LBR", "lb"),
    ("ONZ", "oz"),
    ("APZ", "ozt"),
    ("GRN", "gr"),
    ("STI", "st"),
    ("LTN", "imperial/ton"),
    ("STN", "us_customary/ton"),
    ("CWI", "imperial/hundredweight"),
    ("CWA", "us_customary/hundredweight"),
    ("CTM", "ct"),
    ("LTR", "L"),
    ("MLT", "mL"),
    ("CLT", "cL"),
    ("DLT", "dL"),
    ("HLT", "hL"),
    ("MTQ", "m^3"),
    ("DMQ", "dm^3"),
    ("CMQ", "cm^3"),
    ("MMQ", "mm^3"),
    ("GLI", "imperial/gallon"),
    ("GLL", "us_customary/gallon"),
    ("PTI", "imperial/pint"),
    ("PTL", "us_customary/pint"),
    ("QTI", "imperial/quart"),
    ("QTL", "us_customary/quart"),
    ("OZI", "imperial/fluid_ounce"),
    ("OZA", "us_customary/fluid_ounce"),
    ("BLL", "bbl"),
    ("MTR", "m"),
    ("DMT", "dm"),
    ("CMT", "cm"),
    ("MMT", "mm"),
    ("KMT", "km"),
    ("INH", "in"),
    ("FOT", "ft"),
    ("YRD", "yd"),
    ("SMI", "mi"),
    ("NMI", "nmi"),
    ("MTK", "m^2"),
    ("DMK", "dm^2"),
    ("CMK", "cm^2"),
    ("MMK", "mm^2"),
    ("KMK", "km^2"),
    // HAR and ARE are withdrawn and only read
    ("H18", "ha"),
    ("HAR", "ha"),
    ("H16", "a"),
    ("ARE", "a"),
    ("ACR", "ac"),
    ("INK", "in^2"),
    ("FTK", "ft^2"),
    ("YDK", "yd^2"),
    ("MIK", "mi^2"),
    ("INQ", "in^3"),
    ("FTQ", "ft^3"),
    ("YDQ", "yd^3"),
    ("SEC", "s"),
    ("MIN", "min"),
    ("HUR", "h"),
    ("DAY", "d"),
    ("WEE", "wk"),
    ("MON", "month"),
    ("QAN", "quarter"),
    ("ANN", "year"),
    ("JOU", "J"),
    ("KJO", "kJ"),
    ("3B", "MJ"),
    ("GV", "GJ"),
    ("WHR", "Wh"),
    ("KWH", "kWh"),
    ("MWH", "MWh"),
    ("GWH", "GWh"),
    ("BTU", "BTU"),
    ("WTT", "W"),
    ("KWT", "kW"),
    ("MAW", "MW"),
    ("AMP", "A"),
    ("VLT", "V"),
    ("KVT", "kV"),
    ("OHM", "\u{3a9}"),
    ("AMH", "Ah"),
    ("HTZ", "Hz"),
    ("KHZ", "kHz"),
    ("MHZ", "MHz"),
    ("NEW", "N"),
    ("PAL", "Pa"),
    ("KPA", "kPa"),
    ("BAR", "bar"),
    ("PS", "psi"),
    ("ATM", "atm"),
    ("KEL", "K"),
    ("CEL", "\u{b0}C"),
    ("FAH", "\u{b0}F"),
    ("MTS", "m/s"),
    ("KMH", "km/h"),
    ("KNT", "kn"),
    ("A99", "bit"),
    ("AD", "B"),
    ("2P", "kB"),
    ("4L", "MB"),
    ("E34", "GB"),
    ("E35", "TB"),
    ("C62", "item"),
    ("H87", "item"),
    ("EA", "item"),
    ("PR", "pair"),
    ("DZN", "dozen"),
    ("GRO", "gross"),
    ("HEA", "head"),
    ("IE", "person"),
    ("P1", "%"),
    ("59", "ppm"),
    ("61", "ppb"),
];

impl UnitRegistry {
    /// The unit that a code such as `KGM` stands for.
    pub fn read_rec20(&self, code: &str, budget: &mut WorkBudget) -> Result<Unit, UnitError> {
        let code = code.trim();
        let (_, text) = CODES
            .iter()
            .find(|(one, _)| *one == code)
            .ok_or_else(|| UnitError::UnknownUnit(code.to_owned()))?;
        self.read(text, budget)
    }

    /// The code for a unit, or nothing when none is on record here.
    pub fn rec20_of(
        &self,
        unit: &Unit,
        budget: &mut WorkBudget,
    ) -> Result<Option<&'static str>, UnitError> {
        for (code, text) in CODES {
            if self.read(text, budget)? == *unit {
                return Ok(Some(code));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;
    use crate::tests::{budget, of};

    #[test]
    fn every_code_is_a_unit_and_is_there_once() {
        for (code, text) in CODES {
            let unit = bundled().read_rec20(code, &mut budget()).expect(code);
            assert_eq!(unit, *of("1", text).unit());
            assert_eq!(
                CODES.iter().filter(|one| one.0 == *code).count(),
                1,
                "{code}"
            );
        }
        assert!(bundled().read_rec20("kgm", &mut budget()).is_err());
    }

    #[test]
    fn a_unit_has_one_code_to_be_written_with() {
        let code = |unit| bundled().rec20_of(of("1", unit).unit(), &mut budget());
        assert_eq!(code("kg"), Ok(Some("KGM")));
        assert_eq!(code("item"), Ok(Some("C62")));
        assert_eq!(code("m*m*m"), Ok(Some("MTQ")));
        assert_eq!(code("furlong"), Ok(None));
    }
}
