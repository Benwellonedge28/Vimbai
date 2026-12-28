//! Vimbai's own table of places, their English names and the money they use.
//!
//! The names stay here until the specialist for jurisdictions is built; then it holds them. Members of a monetary union have no
//! money of their own in this table: that follows from their membership.

use super::{CurrencyUsage, JurisdictionReference, UsageRole};
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::standards::iso_4217::day;
use crate::CurrencyError;
use UsageRole::{ForeignOfficial, LegalTender, Official, Territorial};

type Area = (
    &'static str,
    &'static str,
    &'static [(UsageRole, &'static str)],
);

/// Sorted by the letters.
const AREAS: &[Area] = &[
    ("AD", "Andorra", &[(ForeignOfficial, "iso4217/EUR")]),
    ("AE", "United Arab Emirates", &[(Official, "iso4217/AED")]),
    ("AF", "Afghanistan", &[(Official, "iso4217/AFN")]),
    ("AG", "Antigua and Barbuda", &[]),
    ("AI", "Anguilla", &[]),
    ("AL", "Albania", &[(Official, "iso4217/ALL")]),
    ("AM", "Armenia", &[(Official, "iso4217/AMD")]),
    ("AO", "Angola", &[(Official, "iso4217/AOA")]),
    ("AR", "Argentina", &[(Official, "iso4217/ARS")]),
    ("AS", "American Samoa", &[(Territorial, "iso4217/USD")]),
    ("AT", "Austria", &[]),
    ("AU", "Australia", &[(Official, "iso4217/AUD")]),
    ("AW", "Aruba", &[(Official, "iso4217/AWG")]),
    ("AX", "Åland Islands", &[(Territorial, "iso4217/EUR")]),
    ("AZ", "Azerbaijan", &[(Official, "iso4217/AZN")]),
    ("BA", "Bosnia and Herzegovina", &[(Official, "iso4217/BAM")]),
    ("BB", "Barbados", &[(Official, "iso4217/BBD")]),
    ("BD", "Bangladesh", &[(Official, "iso4217/BDT")]),
    ("BE", "Belgium", &[]),
    ("BF", "Burkina Faso", &[]),
    ("BG", "Bulgaria", &[(Official, "historical/BGN")]),
    ("BH", "Bahrain", &[(Official, "iso4217/BHD")]),
    ("BI", "Burundi", &[(Official, "iso4217/BIF")]),
    ("BJ", "Benin", &[]),
    ("BL", "Saint Barthélemy", &[(Territorial, "iso4217/EUR")]),
    ("BM", "Bermuda", &[(Official, "iso4217/BMD")]),
    ("BN", "Brunei", &[(Official, "iso4217/BND")]),
    ("BO", "Bolivia", &[(Official, "iso4217/BOB")]),
    (
        "BQ",
        "Bonaire, Sint Eustatius and Saba",
        &[(Territorial, "iso4217/USD")],
    ),
    ("BR", "Brazil", &[(Official, "iso4217/BRL")]),
    ("BS", "Bahamas", &[(Official, "iso4217/BSD")]),
    (
        "BT",
        "Bhutan",
        &[(Official, "iso4217/BTN"), (LegalTender, "iso4217/INR")],
    ),
    ("BW", "Botswana", &[(Official, "iso4217/BWP")]),
    ("BY", "Belarus", &[(Official, "iso4217/BYN")]),
    ("BZ", "Belize", &[(Official, "iso4217/BZD")]),
    ("CA", "Canada", &[(Official, "iso4217/CAD")]),
    (
        "CC",
        "Cocos (Keeling) Islands",
        &[(Territorial, "iso4217/AUD")],
    ),
    (
        "CD",
        "Democratic Republic of the Congo",
        &[(Official, "iso4217/CDF")],
    ),
    ("CF", "Central African Republic", &[]),
    ("CG", "Republic of the Congo", &[]),
    ("CH", "Switzerland", &[(Official, "iso4217/CHF")]),
    ("CI", "Côte d'Ivoire", &[]),
    ("CK", "Cook Islands", &[(Territorial, "iso4217/NZD")]),
    ("CL", "Chile", &[(Official, "iso4217/CLP")]),
    ("CM", "Cameroon", &[]),
    ("CN", "China", &[(Official, "iso4217/CNY")]),
    ("CO", "Colombia", &[(Official, "iso4217/COP")]),
    ("CR", "Costa Rica", &[(Official, "iso4217/CRC")]),
    ("CU", "Cuba", &[(Official, "iso4217/CUP")]),
    ("CV", "Cabo Verde", &[(Official, "iso4217/CVE")]),
    (
        "CW",
        "Curaçao",
        &[(Official, "historical/ANG"), (Official, "iso4217/XCG")],
    ),
    ("CX", "Christmas Island", &[(Territorial, "iso4217/AUD")]),
    ("CY", "Cyprus", &[]),
    ("CZ", "Czechia", &[(Official, "iso4217/CZK")]),
    ("DE", "Germany", &[]),
    ("DJ", "Djibouti", &[(Official, "iso4217/DJF")]),
    ("DK", "Denmark", &[(Official, "iso4217/DKK")]),
    ("DM", "Dominica", &[]),
    ("DO", "Dominican Republic", &[(Official, "iso4217/DOP")]),
    ("DZ", "Algeria", &[(Official, "iso4217/DZD")]),
    ("EC", "Ecuador", &[(ForeignOfficial, "iso4217/USD")]),
    ("EE", "Estonia", &[]),
    ("EG", "Egypt", &[(Official, "iso4217/EGP")]),
    ("EH", "Western Sahara", &[(Territorial, "iso4217/MAD")]),
    ("ER", "Eritrea", &[(Official, "iso4217/ERN")]),
    ("ES", "Spain", &[]),
    ("ET", "Ethiopia", &[(Official, "iso4217/ETB")]),
    ("FI", "Finland", &[]),
    ("FJ", "Fiji", &[(Official, "iso4217/FJD")]),
    ("FK", "Falkland Islands", &[(Official, "iso4217/FKP")]),
    ("FM", "Micronesia", &[(ForeignOfficial, "iso4217/USD")]),
    ("FO", "Faroe Islands", &[(Territorial, "iso4217/DKK")]),
    ("FR", "France", &[]),
    ("GA", "Gabon", &[]),
    ("GB", "United Kingdom", &[(Official, "iso4217/GBP")]),
    ("GD", "Grenada", &[]),
    ("GE", "Georgia", &[(Official, "iso4217/GEL")]),
    ("GF", "French Guiana", &[(Territorial, "iso4217/EUR")]),
    ("GG", "Guernsey", &[(Territorial, "iso4217/GBP")]),
    ("GH", "Ghana", &[(Official, "iso4217/GHS")]),
    ("GI", "Gibraltar", &[(Official, "iso4217/GIP")]),
    ("GL", "Greenland", &[(Territorial, "iso4217/DKK")]),
    ("GM", "Gambia", &[(Official, "iso4217/GMD")]),
    ("GN", "Guinea", &[(Official, "iso4217/GNF")]),
    ("GP", "Guadeloupe", &[(Territorial, "iso4217/EUR")]),
    ("GQ", "Equatorial Guinea", &[]),
    ("GR", "Greece", &[]),
    ("GT", "Guatemala", &[(Official, "iso4217/GTQ")]),
    ("GU", "Guam", &[(Territorial, "iso4217/USD")]),
    ("GW", "Guinea-Bissau", &[]),
    ("GY", "Guyana", &[(Official, "iso4217/GYD")]),
    ("HK", "Hong Kong", &[(Official, "iso4217/HKD")]),
    ("HN", "Honduras", &[(Official, "iso4217/HNL")]),
    ("HR", "Croatia", &[]),
    ("HT", "Haiti", &[(Official, "iso4217/HTG")]),
    ("HU", "Hungary", &[(Official, "iso4217/HUF")]),
    ("ID", "Indonesia", &[(Official, "iso4217/IDR")]),
    ("IE", "Ireland", &[]),
    ("IL", "Israel", &[(Official, "iso4217/ILS")]),
    ("IM", "Isle of Man", &[(Territorial, "iso4217/GBP")]),
    ("IN", "India", &[(Official, "iso4217/INR")]),
    (
        "IO",
        "British Indian Ocean Territory",
        &[(Territorial, "iso4217/USD")],
    ),
    ("IQ", "Iraq", &[(Official, "iso4217/IQD")]),
    ("IR", "Iran", &[(Official, "iso4217/IRR")]),
    ("IS", "Iceland", &[(Official, "iso4217/ISK")]),
    ("IT", "Italy", &[]),
    ("JE", "Jersey", &[(Territorial, "iso4217/GBP")]),
    ("JM", "Jamaica", &[(Official, "iso4217/JMD")]),
    ("JO", "Jordan", &[(Official, "iso4217/JOD")]),
    ("JP", "Japan", &[(Official, "iso4217/JPY")]),
    ("KE", "Kenya", &[(Official, "iso4217/KES")]),
    ("KG", "Kyrgyzstan", &[(Official, "iso4217/KGS")]),
    ("KH", "Cambodia", &[(Official, "iso4217/KHR")]),
    ("KI", "Kiribati", &[(ForeignOfficial, "iso4217/AUD")]),
    ("KM", "Comoros", &[(Official, "iso4217/KMF")]),
    ("KN", "Saint Kitts and Nevis", &[]),
    ("KP", "North Korea", &[(Official, "iso4217/KPW")]),
    ("KR", "South Korea", &[(Official, "iso4217/KRW")]),
    ("KW", "Kuwait", &[(Official, "iso4217/KWD")]),
    ("KY", "Cayman Islands", &[(Official, "iso4217/KYD")]),
    ("KZ", "Kazakhstan", &[(Official, "iso4217/KZT")]),
    ("LA", "Laos", &[(Official, "iso4217/LAK")]),
    ("LB", "Lebanon", &[(Official, "iso4217/LBP")]),
    ("LC", "Saint Lucia", &[]),
    ("LI", "Liechtenstein", &[(ForeignOfficial, "iso4217/CHF")]),
    ("LK", "Sri Lanka", &[(Official, "iso4217/LKR")]),
    ("LR", "Liberia", &[(Official, "iso4217/LRD")]),
    (
        "LS",
        "Lesotho",
        &[(Official, "iso4217/LSL"), (LegalTender, "iso4217/ZAR")],
    ),
    ("LT", "Lithuania", &[]),
    ("LU", "Luxembourg", &[]),
    ("LV", "Latvia", &[]),
    ("LY", "Libya", &[(Official, "iso4217/LYD")]),
    ("MA", "Morocco", &[(Official, "iso4217/MAD")]),
    ("MC", "Monaco", &[(ForeignOfficial, "iso4217/EUR")]),
    ("MD", "Moldova", &[(Official, "iso4217/MDL")]),
    ("ME", "Montenegro", &[(ForeignOfficial, "iso4217/EUR")]),
    ("MF", "Saint Martin", &[(Territorial, "iso4217/EUR")]),
    ("MG", "Madagascar", &[(Official, "iso4217/MGA")]),
    (
        "MH",
        "Marshall Islands",
        &[(ForeignOfficial, "iso4217/USD")],
    ),
    ("MK", "North Macedonia", &[(Official, "iso4217/MKD")]),
    ("ML", "Mali", &[]),
    ("MM", "Myanmar", &[(Official, "iso4217/MMK")]),
    ("MN", "Mongolia", &[(Official, "iso4217/MNT")]),
    ("MO", "Macao", &[(Official, "iso4217/MOP")]),
    (
        "MP",
        "Northern Mariana Islands",
        &[(Territorial, "iso4217/USD")],
    ),
    ("MQ", "Martinique", &[(Territorial, "iso4217/EUR")]),
    ("MR", "Mauritania", &[(Official, "iso4217/MRU")]),
    ("MS", "Montserrat", &[]),
    ("MT", "Malta", &[]),
    ("MU", "Mauritius", &[(Official, "iso4217/MUR")]),
    ("MV", "Maldives", &[(Official, "iso4217/MVR")]),
    ("MW", "Malawi", &[(Official, "iso4217/MWK")]),
    ("MX", "Mexico", &[(Official, "iso4217/MXN")]),
    ("MY", "Malaysia", &[(Official, "iso4217/MYR")]),
    ("MZ", "Mozambique", &[(Official, "iso4217/MZN")]),
    (
        "NA",
        "Namibia",
        &[(Official, "iso4217/NAD"), (LegalTender, "iso4217/ZAR")],
    ),
    ("NC", "New Caledonia", &[(Official, "iso4217/XPF")]),
    ("NE", "Niger", &[]),
    ("NF", "Norfolk Island", &[(Territorial, "iso4217/AUD")]),
    ("NG", "Nigeria", &[(Official, "iso4217/NGN")]),
    ("NI", "Nicaragua", &[(Official, "iso4217/NIO")]),
    ("NL", "Netherlands", &[]),
    ("NO", "Norway", &[(Official, "iso4217/NOK")]),
    ("NP", "Nepal", &[(Official, "iso4217/NPR")]),
    ("NR", "Nauru", &[(ForeignOfficial, "iso4217/AUD")]),
    ("NU", "Niue", &[(Territorial, "iso4217/NZD")]),
    ("NZ", "New Zealand", &[(Official, "iso4217/NZD")]),
    ("OM", "Oman", &[(Official, "iso4217/OMR")]),
    (
        "PA",
        "Panama",
        &[(Official, "iso4217/PAB"), (ForeignOfficial, "iso4217/USD")],
    ),
    ("PE", "Peru", &[(Official, "iso4217/PEN")]),
    ("PF", "French Polynesia", &[(Official, "iso4217/XPF")]),
    ("PG", "Papua New Guinea", &[(Official, "iso4217/PGK")]),
    ("PH", "Philippines", &[(Official, "iso4217/PHP")]),
    ("PK", "Pakistan", &[(Official, "iso4217/PKR")]),
    ("PL", "Poland", &[(Official, "iso4217/PLN")]),
    (
        "PM",
        "Saint Pierre and Miquelon",
        &[(Territorial, "iso4217/EUR")],
    ),
    ("PN", "Pitcairn Islands", &[(Territorial, "iso4217/NZD")]),
    ("PR", "Puerto Rico", &[(Territorial, "iso4217/USD")]),
    ("PS", "Palestine", &[(ForeignOfficial, "iso4217/ILS")]),
    ("PT", "Portugal", &[]),
    ("PW", "Palau", &[(ForeignOfficial, "iso4217/USD")]),
    ("PY", "Paraguay", &[(Official, "iso4217/PYG")]),
    ("QA", "Qatar", &[(Official, "iso4217/QAR")]),
    ("RE", "Réunion", &[(Territorial, "iso4217/EUR")]),
    ("RO", "Romania", &[(Official, "iso4217/RON")]),
    ("RS", "Serbia", &[(Official, "iso4217/RSD")]),
    ("RU", "Russia", &[(Official, "iso4217/RUB")]),
    ("RW", "Rwanda", &[(Official, "iso4217/RWF")]),
    ("SA", "Saudi Arabia", &[(Official, "iso4217/SAR")]),
    ("SB", "Solomon Islands", &[(Official, "iso4217/SBD")]),
    ("SC", "Seychelles", &[(Official, "iso4217/SCR")]),
    ("SD", "Sudan", &[(Official, "iso4217/SDG")]),
    ("SE", "Sweden", &[(Official, "iso4217/SEK")]),
    ("SG", "Singapore", &[(Official, "iso4217/SGD")]),
    (
        "SH",
        "Saint Helena, Ascension and Tristan da Cunha",
        &[(Official, "iso4217/SHP")],
    ),
    ("SI", "Slovenia", &[]),
    (
        "SJ",
        "Svalbard and Jan Mayen",
        &[(Territorial, "iso4217/NOK")],
    ),
    ("SK", "Slovakia", &[]),
    ("SL", "Sierra Leone", &[(Official, "iso4217/SLE")]),
    ("SM", "San Marino", &[(ForeignOfficial, "iso4217/EUR")]),
    ("SN", "Senegal", &[]),
    ("SO", "Somalia", &[(Official, "iso4217/SOS")]),
    ("SR", "Suriname", &[(Official, "iso4217/SRD")]),
    ("SS", "South Sudan", &[(Official, "iso4217/SSP")]),
    ("ST", "São Tomé and Príncipe", &[(Official, "iso4217/STN")]),
    (
        "SV",
        "El Salvador",
        &[
            (ForeignOfficial, "iso4217/USD"),
            (LegalTender, "iso4217/SVC"),
        ],
    ),
    (
        "SX",
        "Sint Maarten",
        &[(Official, "historical/ANG"), (Official, "iso4217/XCG")],
    ),
    ("SY", "Syria", &[(Official, "iso4217/SYP")]),
    ("SZ", "Eswatini", &[(Official, "iso4217/SZL")]),
    (
        "TC",
        "Turks and Caicos Islands",
        &[(Territorial, "iso4217/USD")],
    ),
    ("TD", "Chad", &[]),
    ("TG", "Togo", &[]),
    ("TH", "Thailand", &[(Official, "iso4217/THB")]),
    ("TJ", "Tajikistan", &[(Official, "iso4217/TJS")]),
    ("TK", "Tokelau", &[(Territorial, "iso4217/NZD")]),
    ("TL", "Timor-Leste", &[(ForeignOfficial, "iso4217/USD")]),
    ("TM", "Turkmenistan", &[(Official, "iso4217/TMT")]),
    ("TN", "Tunisia", &[(Official, "iso4217/TND")]),
    ("TO", "Tonga", &[(Official, "iso4217/TOP")]),
    ("TR", "Türkiye", &[(Official, "iso4217/TRY")]),
    ("TT", "Trinidad and Tobago", &[(Official, "iso4217/TTD")]),
    ("TV", "Tuvalu", &[(ForeignOfficial, "iso4217/AUD")]),
    ("TW", "Taiwan", &[(Official, "iso4217/TWD")]),
    ("TZ", "Tanzania", &[(Official, "iso4217/TZS")]),
    ("UA", "Ukraine", &[(Official, "iso4217/UAH")]),
    ("UG", "Uganda", &[(Official, "iso4217/UGX")]),
    ("US", "United States", &[(Official, "iso4217/USD")]),
    ("UY", "Uruguay", &[(Official, "iso4217/UYU")]),
    ("UZ", "Uzbekistan", &[(Official, "iso4217/UZS")]),
    ("VA", "Vatican City", &[(ForeignOfficial, "iso4217/EUR")]),
    ("VC", "Saint Vincent and the Grenadines", &[]),
    ("VE", "Venezuela", &[(Official, "iso4217/VES")]),
    (
        "VG",
        "British Virgin Islands",
        &[(Territorial, "iso4217/USD")],
    ),
    (
        "VI",
        "United States Virgin Islands",
        &[(Territorial, "iso4217/USD")],
    ),
    ("VN", "Vietnam", &[(Official, "iso4217/VND")]),
    ("VU", "Vanuatu", &[(Official, "iso4217/VUV")]),
    ("WF", "Wallis and Futuna", &[(Official, "iso4217/XPF")]),
    ("WS", "Samoa", &[(Official, "iso4217/WST")]),
    ("XK", "Kosovo", &[(ForeignOfficial, "iso4217/EUR")]),
    ("YE", "Yemen", &[(Official, "iso4217/YER")]),
    ("YT", "Mayotte", &[(Territorial, "iso4217/EUR")]),
    ("ZA", "South Africa", &[(Official, "iso4217/ZAR")]),
    ("ZM", "Zambia", &[(Official, "iso4217/ZMW")]),
    (
        "ZW",
        "Zimbabwe",
        &[
            (Official, "historical/ZWD"),
            (Official, "historical/ZWN"),
            (Official, "historical/ZWR"),
            (Official, "historical/ZWL.2009"),
            (Official, "historical/ZWL.2019"),
            (Official, "iso4217/ZWG"),
        ],
    ),
];

/// Uses whose days are recorded: place, role, currency, first day, last day, source.
type Dated = (
    &'static str,
    UsageRole,
    &'static str,
    (u16, u8, u8),
    Option<(u16, u8, u8)>,
    &'static str,
);

const DATED: &[Dated] = &[
    (
        "ZW",
        LegalTender,
        "iso4217/USD",
        (2009, 1, 29),
        Some((2019, 6, 23)),
        "Zimbabwe, the use of several currencies from 2009; Statutory Instrument 142 of 2019",
    ),
    (
        "ZW",
        LegalTender,
        "iso4217/USD",
        (2020, 3, 29),
        None,
        "Zimbabwe, Statutory Instruments 85 of 2020 and 218 of 2023",
    ),
];

pub(super) fn name_of(code: &str) -> Option<&'static str> {
    let at = AREAS.binary_search_by_key(&code, |area| area.0).ok()?;
    Some(AREAS[at].1)
}

pub(crate) fn every_usage() -> Result<Vec<CurrencyUsage>, CurrencyError> {
    let own = SourceReference::new("Vimbai's own table, jurisdiction/areas.rs")?;
    let mut all = Vec::new();
    for (code, _, uses) in AREAS {
        let place = JurisdictionReference::read(code)?;
        for (role, currency) in *uses {
            all.push(CurrencyUsage {
                place,
                currency: CurrencyId::parse(currency)?,
                role: *role,
                period: EffectivePeriod::NOT_RECORDED,
                source: own.clone(),
            });
        }
    }
    for (code, role, currency, first, last, source) in DATED {
        all.push(CurrencyUsage {
            place: JurisdictionReference::read(code)?,
            currency: CurrencyId::parse(currency)?,
            role: *role,
            period: EffectivePeriod::new(Some(day(*first)?), last.map(day).transpose()?)?,
            source: SourceReference::new(source)?,
        });
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn every_place_has_a_name_and_a_money() {
        assert!(AREAS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let on = day((2026, 12, 1)).expect("a day");
        for (code, name, _) in AREAS {
            let place = JurisdictionReference::read(code).expect("a place");
            assert_eq!(place.name(), Some(*name));
            assert!(!bundled().official_in(place, on).is_empty(), "{name}");
        }
        // and every member of a union is in the table
        let mut members = bundled().unions().iter().flat_map(|union| union.members());
        assert!(members.all(|one| one.place.name().is_some()));
    }
}
