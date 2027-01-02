# Recovery cut vectors

`vectors.json` holds the cuts a recovery saw, each complete or not, and the last state the recovery can stand on: the latest complete
cut, with any higher incomplete cut reported beside it. `tests/recovery_contracts.rs` checks every case.
