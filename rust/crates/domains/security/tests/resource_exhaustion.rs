#![forbid(unsafe_code)]

use std::{io, num::NonZeroUsize};

use serde_json::json;
use vimbai_common::{
    money::{measure_plain_decimal, PlainDecimalError},
    Money,
};
use vimbai_service_security::{
    monetary_security::{
        contract::journal_policy_total, precision::input_validation::check_journal_amounts,
    },
    resource_security::{admission_control::read_complete, budgets::ByteBudget},
};

fn budget(limit: usize) -> NonZeroUsize {
    NonZeroUsize::new(limit).unwrap()
}

#[test]
fn read_complete_refuses_infinite_or_oversized_inputs_at_the_probe_boundary() {
    assert_eq!(
        read_complete(b"abcd".as_slice(), ByteBudget::new(budget(4)))
            .unwrap()
            .as_slice(),
        b"abcd"
    );
    let infinite = read_complete(io::repeat(b'x'), ByteBudget::new(budget(4))).unwrap_err();
    assert_eq!(infinite.kind(), io::ErrorKind::InvalidData);
    let mut input = b"abcdefg".as_slice();
    assert!(read_complete(&mut input, ByteBudget::new(budget(4))).is_err());
    assert_eq!(input, b"fg");
}

#[test]
fn decimal_admission_rejects_exponents_and_finds_the_exact_scale() {
    assert_eq!(measure_plain_decimal("0.000001000", budget(12)), Ok(6));
    assert_eq!(
        measure_plain_decimal("99999", budget(4)),
        Err(PlainDecimalError::DigitBudget)
    );
    assert_eq!(
        measure_plain_decimal("1e99999999", budget(20)),
        Err(PlainDecimalError::Invalid)
    );
    assert_eq!(
        measure_plain_decimal("+.", budget(2)),
        Err(PlainDecimalError::Invalid)
    );

    let payload = |amount| json!({"lines": [{"debit": amount, "credit": null}]});
    assert!(check_journal_amounts(&payload("0.000001000"), budget(12)).is_ok());
    assert!(check_journal_amounts(&payload("0.0000001"), budget(12)).is_err());
    assert!(check_journal_amounts(&payload("1.00000000000000"), budget(12)).is_err());
    assert!(check_journal_amounts(&json!({"lines": [{"debit": 1.5}]}), budget(12)).is_err());
}

#[test]
fn derived_money_never_rounds_at_the_security_policy_boundary() {
    let checked = |amount| journal_policy_total(&Money::parse(amount).unwrap(), budget(12));
    assert_eq!(checked("1.000000").unwrap(), "1");
    assert_eq!(checked("12.000001").unwrap(), "12.000001");
    assert!(checked("12.0000001").is_err());
    assert!(checked("1000000000000").is_err());
    assert!(checked("0").is_err());
}

#[test]
fn manual_journal_checks_aggregate_limits_and_does_not_ignore_currency() {
    use vimbai_service_security::monetary_security::{
        resources::JournalAmountLimits, validation::check_manual_journal,
    };

    let limits = JournalAmountLimits {
        max_lines: budget(2),
        max_operand_bytes: budget(8),
        max_scan_work: budget(10),
    };
    let good = json!({"lines":[{"debit":"1.00"},{"credit":"1.00"}]});
    assert!(check_manual_journal(&good, budget(8), Some(limits)).is_ok());

    let mut too_many = good.clone();
    too_many["lines"]
        .as_array_mut()
        .unwrap()
        .push(json!({"credit":"0"}));
    for (value, configured, code) in [
        (&too_many, limits, "amount_line_budget_exhausted"),
        (
            &good,
            JournalAmountLimits {
                max_operand_bytes: budget(7),
                ..limits
            },
            "amount_input_budget_exhausted",
        ),
        (
            &good,
            JournalAmountLimits {
                max_scan_work: budget(9),
                ..limits
            },
            "amount_work_budget_exhausted",
        ),
    ] {
        let error = check_manual_journal(value, budget(8), Some(configured)).unwrap_err();
        assert!(error.to_string().contains(code));
    }

    let mut altered = good.clone();
    altered["lines"][0]["currency"] = json!(null);
    assert!(check_manual_journal(&altered, budget(8), None).is_err());
    altered["lines"][0]
        .as_object_mut()
        .unwrap()
        .remove("currency");
    altered["rounding_evidence"] = json!({});
    assert!(check_manual_journal(&altered, budget(8), None).is_err());
}

#[test]
fn monetary_rounding_is_reproducible_and_bound_to_currency_scope_revision_and_input() {
    use vimbai_service_security::monetary_security::{
        currency_binding::require_bound_currency,
        rounding::{
            evidence::{capture, RoundingEvidence},
            policy_binding::RoundingPolicy,
            validation::verify,
        },
    };

    let revision = "a".repeat(64);
    let successor = "b".repeat(64);
    let policy =
        RoundingPolicy::for_currency_display("book", Some("org"), &revision, "USD").unwrap();
    let evidence = capture(&policy, "USD", "1.225", budget(16)).unwrap();
    assert_eq!(evidence.result(), "1.22");
    assert_eq!(evidence.adjustment(), "-0.005");
    assert!(verify(&policy, "1.225", &evidence, budget(16)).is_ok());
    assert!(verify(&policy, "1.224", &evidence, budget(16)).is_err());
    assert!(capture(&policy, "JPY", "1.225", budget(16)).is_err());
    assert!(capture(&policy, "USD", "1e5", budget(16)).is_err());
    assert!(require_bound_currency("ZZZ", "ZZZ").is_err());
    assert!(require_bound_currency("USD", "usd").is_err());

    let yen = RoundingPolicy::for_currency_display("book", Some("org"), &revision, "JPY").unwrap();
    let yen_evidence = capture(&yen, "JPY", "-1.5", budget(16)).unwrap();
    assert_eq!(yen_evidence.result(), "-2");
    assert_eq!(yen_evidence.adjustment(), "-0.5");
    let newer =
        RoundingPolicy::for_currency_display("book", Some("org"), &successor, "USD").unwrap();
    let independent = RoundingPolicy::for_currency_display("book", None, &revision, "USD").unwrap();
    assert!(verify(&newer, "1.225", &evidence, budget(16)).is_err());
    assert!(verify(&independent, "1.225", &evidence, budget(16)).is_err());

    let mut encoded = serde_json::to_value(evidence).unwrap();
    encoded["result"] = json!("1.23");
    let altered: RoundingEvidence = serde_json::from_value(encoded).unwrap();
    assert!(verify(&policy, "1.225", &altered, budget(16)).is_err());
}
