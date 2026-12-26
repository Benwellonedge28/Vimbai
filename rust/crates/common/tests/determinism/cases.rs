//! The same bytes on every computer.

use vimbai_common::cryptography::hashing::sha256;
use vimbai_common::encoding::canonical::write_record;
use vimbai_common::foundation::{Name, SemanticEdition};
use vimbai_common::numeric::approximation::exponential;
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};
use vimbai_common::primitives::identifiers::{derived_key, Namespace};
use vimbai_common::primitives::values::Presence;

use super::{budget, written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    (|| match case.operation.as_str() {
        "canonical_decimal" => written(&case.decimal("value")?).map(Some),
        "record_digest" => {
            let meaning =
                SemanticEdition::new(Name::new(case.text("name"))?, case.number("edition"))?;
            let fields = case.list("fields").into_iter().map(|field| {
                let (key, value) = field.split_once('=').expect("key=value");
                let value = match value {
                    "(absent)" => Presence::Absent,
                    "(null)" => Presence::Null,
                    value => Presence::Present(value.as_bytes()),
                };
                (key, value)
            });
            let bytes = write_record(&meaning, fields.collect(), budget)?;
            Ok(Some(sha256(&bytes).hex()))
        }
        "derived_key" => {
            let namespace = Namespace::within(Name::new(case.text("kind"))?, case.text("scope"))?;
            derived_key(&namespace, case.text("content").as_bytes(), budget).map(Some)
        }
        "exponential" => {
            let answer = exponential(&case.decimal("value")?, case.number("places"), budget)?;
            let shown = Scale::new(case.number("shown"));
            let policy = QuantizationPolicy::to_places(shown, RoundingMode::HalfEven);
            written(&answer.rounded(&policy, budget)?).map(Some)
        }
        _ => Ok(None),
    })()
    .transpose()
}
