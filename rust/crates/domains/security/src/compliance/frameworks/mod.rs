//! Validate references into explicitly supported framework editions.

mod iso_22301;
mod iso_27001;
mod iso_27701;
mod jurisdictional;
mod nist_ssdf;
mod owasp_asvs;
mod owasp_masvs;
mod soc2;

use serde::Serialize;

use super::{controls::Surface, Control};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Framework {
    Iso27001_2022,
    Iso27701_2025,
    Iso22301_2019,
    Soc2Tsc2017Pof2022,
    OwaspAsvs500,
    OwaspMasvs210,
    NistSsdf11,
    Jurisdictional,
}

impl Framework {
    pub(crate) fn admits(self, reference: &str, control: Control) -> bool {
        use Framework::*;
        let surface = control.surface();
        match self {
            Iso27001_2022 => iso_27001::admits(reference, surface),
            Iso27701_2025 => iso_27701::admits(reference, surface),
            Iso22301_2019 => iso_22301::admits(reference, surface),
            Soc2Tsc2017Pof2022 => soc2::admits(reference, surface),
            OwaspAsvs500 => owasp_asvs::admits(reference, surface),
            OwaspMasvs210 => owasp_masvs::admits(reference, surface),
            NistSsdf11 => nist_ssdf::admits(reference, surface),
            Jurisdictional => jurisdictional::admits(reference),
        }
    }
}

fn numeric_path(reference: &str, minimum: usize, maximum: usize) -> bool {
    let mut count = 0;
    for part in reference.split('.') {
        if part.is_empty()
            || part.starts_with('0')
            || !part.bytes().all(|byte| byte.is_ascii_digit())
        {
            return false;
        }
        count += 1;
        if count > maximum {
            return false;
        }
    }
    count >= minimum
}
