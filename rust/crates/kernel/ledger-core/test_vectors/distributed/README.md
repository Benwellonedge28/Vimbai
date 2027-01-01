# Stream position vectors

`vectors.json` holds pairs of positions, each a stream and a number, and whether they can be put in order. Only positions in the same
stream compare; the same number in two streams is two places. `tests/offline_contracts.rs` checks every pair.
