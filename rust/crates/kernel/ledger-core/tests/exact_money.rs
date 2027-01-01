//! Money across the public face: a very large amount with six places survives being read and written, and zero, nothing and a
//! millionth are three different answers.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use vimbai_common::Money;
use vimbai_ledger_core::monetary::conservation::{conserved, Conserved};
use vimbai_ledger_core::monetary::exact_totals::exact_total;

#[test]
fn a_twenty_one_digit_amount_survives_the_round_trip() {
    let big = money("123456789012345678901.550001");
    assert_eq!(money(&big.to_fixed(6)), big);
    assert_eq!(big.to_fixed(6), "123456789012345678901.550001");
}

#[test]
fn zero_nothing_and_a_millionth_are_different() {
    assert_eq!(exact_total(&[], true), Some(Money::zero()));
    assert_eq!(exact_total(&[money("1")], false), None);
    assert_eq!(
        conserved(&money("1"), &[money("0.999999")]),
        Conserved::Residual(money("0.000001"))
    );
}

#[test]
fn every_monetary_vector_gives_its_hand_worked_result() {
    use std::collections::BTreeSet;
    use vimbai_ledger_core::monetary::allocation::residuals::residual;
    use vimbai_ledger_core::monetary::precision::scale_constraints::within_journal_scale;

    let held: serde_json::Value =
        serde_json::from_str(include_str!("../test_vectors/monetary/vectors.json"))
            .expect("the vectors read");
    assert_eq!(held["version"], 1, "an unknown version is refused");
    let vectors = held["vectors"].as_array().expect("a list");
    let mut ids = BTreeSet::new();
    for one in vectors {
        let id = one["id"].as_str().expect("an id");
        assert!(ids.insert(id.to_owned()), "{id} twice");
        let inputs: Vec<&str> = one["inputs"]
            .as_array()
            .expect("inputs")
            .iter()
            .map(|v| v.as_str().expect("text"))
            .collect();
        let expected = one["expected"].as_str().expect("an expected result");
        let got = match one["op"].as_str().expect("an op") {
            "sum" => {
                Money::sum(&inputs.iter().map(|text| money(text)).collect::<Vec<_>>()).to_fixed(6)
            }
            "minus" => money(inputs[0]).minus(&money(inputs[1])).to_fixed(6),
            "scale" => {
                if within_journal_scale(&money(inputs[0])) {
                    money(inputs[0]).to_fixed(6)
                } else {
                    "refused".to_owned()
                }
            }
            "residual" => residual(
                &money(inputs[0]),
                &inputs[1..]
                    .iter()
                    .map(|text| money(text))
                    .collect::<Vec<_>>(),
            )
            .to_fixed(6),
            "currencies" => {
                let mut net = std::collections::BTreeMap::new();
                for text in &inputs {
                    let (currency, amount) = text.split_once(':').expect("currency:amount");
                    let held = net.entry(currency).or_insert_with(Money::zero);
                    *held = held.plus(&money(amount));
                }
                if net.values().all(Money::is_zero) {
                    "balanced".to_owned()
                } else {
                    "unbalanced".to_owned()
                }
            }
            other => panic!("{id}: unknown op {other}"),
        };
        assert_eq!(got, expected, "{id}");
    }
    assert_eq!(ids.len(), 8);
}
