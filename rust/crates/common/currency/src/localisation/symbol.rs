//! The signs written beside an amount.

use crate::definition::CurrencyDefinition;
use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;
use crate::CurrencyError;

/// `symbol` tells the currency apart from every other that is in use with it, such as `US$`. `narrow` is the short one people write at
/// home, such as `$`, and many currencies may share it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencySymbol {
    pub currency: CurrencyId,
    pub symbol: String,
    pub narrow: String,
}

impl CurrencySymbol {
    pub fn check(&self) -> Result<(), CurrencyError> {
        let fits = |sign: &str| {
            (1..=8).contains(&sign.chars().count())
                && sign.trim() == sign
                && !sign.chars().any(|one| one.is_numeric() || one.is_control())
        };
        if fits(&self.symbol) && fits(&self.narrow) {
            Ok(())
        } else {
            let named = format!("the symbol of {}", self.currency);
            Err(CurrencyError::InvalidDefinition(named))
        }
    }
}

/// Code, symbol, narrow symbol. A currency that is not here is written with its code.
const SYMBOLS: &[(&str, &str, &str)] = &[
    ("AOA", "Kz", "Kz"),
    ("ARS", "AR$", "$"),
    ("AUD", "A$", "$"),
    ("AZN", "₼", "₼"),
    ("BBD", "Bds$", "$"),
    ("BDT", "৳", "৳"),
    ("BRL", "R$", "R$"),
    ("BSD", "B$", "$"),
    ("BWP", "P", "P"),
    ("BZD", "BZ$", "$"),
    ("CAD", "CA$", "$"),
    ("CHF", "CHF", "Fr"),
    ("CLP", "CLP$", "$"),
    ("CNY", "CN¥", "¥"),
    ("COP", "COL$", "$"),
    ("CRC", "₡", "₡"),
    ("CZK", "Kč", "Kč"),
    ("DKK", "DKK", "kr"),
    ("DOP", "RD$", "$"),
    ("EGP", "E£", "£"),
    ("EUR", "€", "€"),
    ("GBP", "£", "£"),
    ("GEL", "₾", "₾"),
    ("GHS", "GH₵", "₵"),
    ("GTQ", "Q", "Q"),
    ("HKD", "HK$", "$"),
    ("HUF", "Ft", "Ft"),
    ("IDR", "Rp", "Rp"),
    ("ILS", "₪", "₪"),
    ("INR", "₹", "₹"),
    ("ISK", "ISK", "kr"),
    ("JMD", "J$", "$"),
    ("JPY", "¥", "¥"),
    ("KES", "KSh", "KSh"),
    ("KHR", "៛", "៛"),
    ("KRW", "₩", "₩"),
    ("KZT", "₸", "₸"),
    ("LAK", "₭", "₭"),
    ("LKR", "LKR", "Rs"),
    ("LRD", "L$", "$"),
    ("MNT", "₮", "₮"),
    ("MWK", "MK", "MK"),
    ("MXN", "MX$", "$"),
    ("MYR", "RM", "RM"),
    ("MZN", "MT", "MT"),
    ("NAD", "N$", "$"),
    ("NGN", "₦", "₦"),
    ("NIO", "C$", "C$"),
    ("NOK", "NOK", "kr"),
    ("NPR", "NPR", "Rs"),
    ("NZD", "NZ$", "$"),
    ("PEN", "S/", "S/"),
    ("PHP", "₱", "₱"),
    ("PKR", "PKR", "Rs"),
    ("PLN", "zł", "zł"),
    ("PYG", "₲", "₲"),
    ("RUB", "₽", "₽"),
    ("RWF", "RF", "RF"),
    ("SEK", "SEK", "kr"),
    ("SGD", "S$", "$"),
    ("THB", "฿", "฿"),
    ("TRY", "₺", "₺"),
    ("TTD", "TT$", "$"),
    ("TWD", "NT$", "$"),
    ("TZS", "TSh", "TSh"),
    ("UAH", "₴", "₴"),
    ("UGX", "USh", "USh"),
    ("USD", "US$", "$"),
    ("VND", "₫", "₫"),
    ("XAF", "FCFA", "FCFA"),
    ("XCD", "EC$", "$"),
    ("XOF", "F\u{202f}CFA", "F\u{202f}CFA"),
    ("ZAR", "R", "R"),
    ("ZMW", "K", "K"),
    ("ZWG", "ZiG", "ZiG"),
];

pub(crate) fn every_symbol() -> Result<Vec<CurrencySymbol>, CurrencyError> {
    let read = |&(code, symbol, narrow): &(&str, &str, &str)| {
        Ok(CurrencySymbol {
            currency: CurrencyId::parse(&format!("iso4217/{code}"))?,
            symbol: symbol.to_owned(),
            narrow: narrow.to_owned(),
        })
    };
    SYMBOLS.iter().map(read).collect()
}

impl CurrencyRegistry {
    pub fn symbol_of(&self, currency: &CurrencyId) -> Option<&CurrencySymbol> {
        self.symbols().iter().find(|one| one.currency == *currency)
    }

    /// Every currency that is written with this sign. `$` gives many, and none of them is chosen.
    pub fn shown_as<'a>(&'a self, sign: &str) -> impl Iterator<Item = &'a CurrencyDefinition> + 'a {
        let sign = sign.trim().to_owned();
        self.symbols()
            .iter()
            .filter(move |one| one.symbol == sign || one.narrow == sign)
            .filter_map(|one| self.by_identity(&one.currency))
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::bundled;

    fn shown_as(sign: &str) -> Vec<&'static str> {
        bundled()
            .shown_as(sign)
            .map(|one| one.code.as_str())
            .collect()
    }

    #[test]
    fn a_dollar_sign_alone_does_not_say_which_dollar() {
        assert!(shown_as("$").len() > 10);
        assert_eq!(shown_as("US$"), ["USD"]);
        assert_eq!(shown_as("¥"), ["CNY", "JPY"]);
        assert_eq!(shown_as("ZiG"), ["ZWG"]);
        assert!(shown_as("").is_empty());
        // a sign is not a code
        assert!(bundled().money("$").is_err());
    }
}
