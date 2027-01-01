# Monetary test vectors

`vectors.json` holds exact money cases: very large magnitudes, the sixth place, amounts past six places (refused, never rounded),
residuals of a split, and two currencies that must not net against each other. Each expected value was worked out by hand in decimal,
not by this crate, so the crate is checked against something it did not produce.

Each vector has an `id` (unique), an `op` (`sum`, `minus`, `scale`, `residual` or `currencies`), its `inputs` as exact decimal strings
and its `expected` result. `tests/exact_money.rs` reads the file, refuses an unknown `version` or `op`, and checks every vector.
