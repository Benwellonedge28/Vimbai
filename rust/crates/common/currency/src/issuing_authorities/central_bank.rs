//! Vimbai's own table of issuers.

use super::{AuthorityReference, AuthorityType, Issuance};
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::CurrencyError;
use AuthorityType::{CentralBank, MonetaryAuthority, PrivateIssuer};

/// The issuer, and the currencies it issues. A currency that is not here has no issuer on record.
const ISSUERS: &[(&str, AuthorityType, &str)] = &[
    (
        "Reserve Bank of Zimbabwe",
        CentralBank,
        "iso4217/ZWG historical/ZWD historical/ZWN historical/ZWR historical/ZWL.2009 historical/ZWL.2019",
    ),
    ("South African Reserve Bank", CentralBank, "iso4217/ZAR"),
    ("Bank of Botswana", CentralBank, "iso4217/BWP"),
    ("Bank of Namibia", CentralBank, "iso4217/NAD"),
    ("Central Bank of Lesotho", CentralBank, "iso4217/LSL"),
    ("Central Bank of Eswatini", CentralBank, "iso4217/SZL"),
    ("Bank of Zambia", CentralBank, "iso4217/ZMW"),
    ("Reserve Bank of Malawi", CentralBank, "iso4217/MWK"),
    ("Banco de Moçambique", CentralBank, "iso4217/MZN"),
    ("Banco Nacional de Angola", CentralBank, "iso4217/AOA"),
    ("Banque Centrale du Congo", CentralBank, "iso4217/CDF"),
    ("Bank of Tanzania", CentralBank, "iso4217/TZS"),
    ("Central Bank of Kenya", CentralBank, "iso4217/KES"),
    ("Bank of Uganda", CentralBank, "iso4217/UGX"),
    ("National Bank of Rwanda", CentralBank, "iso4217/RWF"),
    ("Central Bank of Nigeria", CentralBank, "iso4217/NGN"),
    ("Bank of Ghana", CentralBank, "iso4217/GHS"),
    (
        "Banque Centrale des États de l'Afrique de l'Ouest",
        CentralBank,
        "iso4217/XOF",
    ),
    (
        "Banque des États de l'Afrique Centrale",
        CentralBank,
        "iso4217/XAF",
    ),
    ("Central Bank of Egypt", CentralBank, "iso4217/EGP"),
    ("Bank Al-Maghrib", CentralBank, "iso4217/MAD"),
    ("Federal Reserve System", CentralBank, "iso4217/USD"),
    ("European Central Bank", CentralBank, "iso4217/EUR"),
    (
        "National central banks of the euro area",
        CentralBank,
        "iso4217/EUR",
    ),
    ("Bank of England", CentralBank, "iso4217/GBP"),
    (
        "Banks in Scotland and Northern Ireland that may issue notes",
        PrivateIssuer,
        "iso4217/GBP",
    ),
    ("Bank of Japan", CentralBank, "iso4217/JPY"),
    ("People's Bank of China", CentralBank, "iso4217/CNY"),
    ("Reserve Bank of India", CentralBank, "iso4217/INR"),
    ("Swiss National Bank", CentralBank, "iso4217/CHF"),
    ("Bank of Canada", CentralBank, "iso4217/CAD"),
    ("Reserve Bank of Australia", CentralBank, "iso4217/AUD"),
    ("Reserve Bank of New Zealand", CentralBank, "iso4217/NZD"),
    ("Sveriges Riksbank", CentralBank, "iso4217/SEK"),
    ("Norges Bank", CentralBank, "iso4217/NOK"),
    ("Danmarks Nationalbank", CentralBank, "iso4217/DKK"),
    ("Banco Central do Brasil", CentralBank, "iso4217/BRL"),
    ("Banco de México", CentralBank, "iso4217/MXN"),
    (
        "Hong Kong Monetary Authority",
        MonetaryAuthority,
        "iso4217/HKD",
    ),
    (
        "Banks in Hong Kong that may issue notes",
        PrivateIssuer,
        "iso4217/HKD",
    ),
    (
        "Monetary Authority of Singapore",
        CentralBank,
        "iso4217/SGD",
    ),
    ("Central Bank of Kuwait", CentralBank, "iso4217/KWD"),
    ("Central Bank of the UAE", CentralBank, "iso4217/AED"),
    ("Bulgarian National Bank", CentralBank, "historical/BGN"),
    (
        "Centrale Bank van Curaçao en Sint Maarten",
        CentralBank,
        "iso4217/XCG historical/ANG",
    ),
    ("Eastern Caribbean Central Bank", CentralBank, "iso4217/XCD"),
];

pub(crate) fn every_issuance() -> Result<Vec<Issuance>, CurrencyError> {
    let source = SourceReference::new("Vimbai's own table, issuing_authorities/central_bank.rs")?;
    let mut all = Vec::new();
    for (name, kind, currencies) in ISSUERS {
        for currency in currencies.split(' ') {
            all.push(Issuance {
                currency: CurrencyId::parse(currency)?,
                authority: AuthorityReference::new(name, *kind)?,
                period: EffectivePeriod::NOT_RECORDED,
                source: source.clone(),
            });
        }
    }
    Ok(all)
}
