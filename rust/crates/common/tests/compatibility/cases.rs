//! What older versions wrote, and versions nobody knows.

use vimbai_common::compatibility::{legacy_seconds, parse_legacy_decimal_text, LegacyFormat};
use vimbai_common::cryptography::digest::DigestAlgorithm;
use vimbai_common::errors::CommonError;
use vimbai_common::foundation::{Name, SemanticEdition};
use vimbai_common::hash::sha256_hex;
use vimbai_common::numeric::decimal::{canonical_decimal, Decimal};
use vimbai_common::numeric::rounding::RoundingMode;
use vimbai_common::primitives::values::Presence;

use super::{budget, written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    (|| match case.operation.as_str() {
        "write_in_edition" => {
            let edition =
                SemanticEdition::new(Name::new(case.text("form"))?, case.number("edition"))?;
            canonical_decimal(&case.decimal("value")?, &edition, budget).map(Some)
        }
        "rounding_name" => Ok(Some(
            RoundingMode::from_code(case.text("name"))?.code().into(),
        )),
        "digest_name" => Ok(Some(
            DigestAlgorithm::from_name(case.text("name"))?.name().into(),
        )),
        "failure_code" => Ok(Some(
            CommonError::from_code(case.text("code"))?.code().into(),
        )),
        "old_amount" => {
            let format = match case.text("format") {
                "typed" => LegacyFormat::PlainText,
                _ => LegacyFormat::PrintedFloat,
            };
            let text = Presence::Present(case.text("text"));
            let read = parse_legacy_decimal_text(text, format, budget)?;
            let amount: &Decimal = read.value();
            Ok(Some(format!("{} from {}", written(amount)?, read.text())))
        }
        "old_moment" => Ok(Some(
            legacy_seconds(case.text("seconds"), budget)?.to_string(),
        )),
        "old_digest" => Ok(Some(sha256_hex(case.text("text").as_bytes()))),
        _ => Ok(None),
    })()
    .transpose()
}
