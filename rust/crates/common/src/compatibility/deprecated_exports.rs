//! Which older names have a successor.
//!
//! The design keeps the older names as short forms (`COMMON-DESIGN.md`, 43.1). They are not a second way of working: each gives
//! the answer its successor gives, and refuses what cannot be read. New code that needs more than the short form uses the successor.
//! `ids::service_id` is the exception: it still makes a key from the clock, until a source of random numbers is approved.

/// An older public name and the one that takes its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    pub old: &'static str,
    pub new: &'static str,
}

const fn moved(old: &'static str, new: &'static str) -> Moved {
    Moved { old, new }
}

/// Names without a successor yet are not listed. A successor may refuse what the older one let pass, so moving is not only renaming.
pub const MOVED: &[Moved] = &[
    moved("clock::unix_seconds", "temporal::clocks::SystemWallClock"),
    moved(
        "clock::unix_microseconds",
        "temporal::clocks::SystemWallClock",
    ),
    moved("clock::moment", "temporal::clocks::SystemWallClock"),
    moved("dates::day_of", "temporal::read_date"),
    moved("dates::days_between", "temporal::CivilDate"),
    moved("dates::date_of", "temporal::CivilDate"),
    moved("dates::date_after", "temporal::CivilDate"),
    moved("dates::instant_of", "temporal::read_moment"),
    moved("dates::written_at", "temporal::Instant"),
    moved("hash::sha256_hex", "cryptography::hashing::sha256"),
    moved("ids::service_id", "primitives::identifiers::random_key"),
    moved("ledger::replayed_balances", "accumulation::KeyedTotals"),
    moved("money::amount_of", "encoding::structured::number_field"),
    moved("normal::payload_text", "encoding::structured::text_field"),
];

/// Names that worked in binary fractions, which cannot hold a tenth. Nobody used them any more and they are gone; this is where
/// each kind of work is done now, in exact decimals.
pub const REMOVED: &[Moved] = &[
    moved("py_round", "numeric::rounding::quantize"),
    moved("py_round2", "numeric::rounding::quantize"),
    moved("py_float_repr", "Money::to_every_place"),
    moved("numbers::round_dp", "numeric::rounding::quantize"),
    moved("numbers::money", "monetary::conversion::quantize_amount"),
    moved("numbers::python_float", "Money::to_every_place"),
    moved("normal::erf", "numeric::approximation::normal_below"),
    moved("normal::norm_cdf", "numeric::approximation::normal_below"),
    moved("normal::norm_pdf", "numeric::approximation::normal_height"),
    moved("money::Money::from_f64_shortest", "Money::from_number"),
    moved("money::Money::to_f64_lossy", "Money::to_every_place"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_short_form_gives_the_answer_of_its_successor() {
        use crate::{cryptography::hashing::sha256, dates, hash, temporal};
        for text in [
            "2026-02-28",
            "2024-02-29",
            "2026-02-29",
            "2026-02-31",
            "soon",
        ] {
            let read = temporal::read_date(text).ok().map(|day| day.day_number());
            assert_eq!(dates::day_of(text), read, "{text}");
        }
        for text in [
            "2026-11-13T14:00:00Z",
            "2026-11-13T14:00:00+02:00",
            "2026-11-13T14:99:00Z",
        ] {
            let read = temporal::read_moment(text).and_then(|moment| moment.instant());
            let read = read.ok().map(|at| at.unix_nanoseconds() / 1_000_000_000);
            let short = dates::instant_of(text).map(|seconds| seconds as i128);
            assert_eq!(short, read, "{text}");
        }
        assert_eq!(hash::sha256_hex(b"abc"), sha256(b"abc").hex());
    }

    /// Using every name makes the compiler check that it still exists.
    #[test]
    fn both_the_old_and_the_new_names_exist() {
        #[allow(unused_imports)]
        use crate::{
            accumulation::KeyedTotals,
            clock::{moment, unix_microseconds, unix_seconds},
            cryptography::hashing::sha256,
            dates::{date_after, date_of, day_of, days_between, instant_of, written_at},
            encoding::structured::{number_field, text_field},
            hash::sha256_hex,
            ids::service_id,
            ledger::replayed_balances,
            monetary::conversion::quantize_amount,
            money::amount_of,
            normal::payload_text,
            numeric::approximation::{normal_below, normal_height},
            numeric::rounding::quantize,
            primitives::identifiers::random_key,
            temporal::{clocks::SystemWallClock, read_date, read_moment, CivilDate, Instant},
        };
        let _: [fn(&crate::Money) -> String; 1] = [crate::Money::to_every_place];
        let _ = crate::Money::from_number;
        let old: BTreeSet<_> = MOVED.iter().map(|moved| moved.old).collect();
        assert_eq!(old.len(), MOVED.len());
        let imports = include_str!("deprecated_exports.rs");
        let imports = &imports[imports.find("use crate::{").expect("the list above")..];
        for name in MOVED
            .iter()
            .flat_map(|moved| [moved.old, moved.new])
            .chain(REMOVED.iter().map(|moved| moved.new))
        {
            let last = name.rsplit("::").next().expect("a name");
            assert!(imports.contains(last), "{name} is not checked above");
        }
    }
}
