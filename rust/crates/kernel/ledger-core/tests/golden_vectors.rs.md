# tests/golden_vectors.rs

## As built, 2027-01-01

Reads the format 1 golden vectors in `test_vectors/canonicalisation/format-one-journal.json` and reproduces each stamp byte for byte,
each after the one before. The vectors were worked out by a separate encoder written from the specification of format 1, not from this
crate's code: an entry from the start of a history, one recorded in money the Book used to keep with its lines stored out of order and a
thirty-digit amount, and a whole reversal with no day. A mismatch means the encoder or the specification moved, and the format would then
no longer be format 1.
