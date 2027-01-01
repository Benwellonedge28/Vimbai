# Format 1 golden vectors

`format-one-journal.json` holds three stored journal entries, each with the stamp before it and its own stamp under format 1. They were
worked out by an encoder written separately from the specification of format 1 in `src/canonicalisation/journal_encoding.rs` and
`src/integrity/hash_chains/stored_journal.rs`, not by this crate. `tests/golden_vectors.rs` checks that the crate reproduces each one.
These values never change: a new rule is a new format, with vectors of its own.

`vectors.json` holds pairs of stored entries and whether format 1 must give them the same stamp: the same entry with its keys in another
order, its numbered lines listed in another order, or its amounts written with fewer places, is the same; the same entry in another Book,
with its lines numbered the other way round, or with an amount one millionth larger, is not. `tests/canonicalisation.rs` checks every pair.
