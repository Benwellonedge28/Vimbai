# Treasury compatibility test suite

Pinned source: [rust/crates/calculations/treasury_fx/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/tests.rs). Git blob `641c10c83a4cd16d1c6c5447357ccb374f75b328`.

**Observed at the pin.** Parity fixtures cover conversion paths, target scale, rounding ties, legacy latest rate despite date, translation and hedge quirks.

**Implementation and preservation contract.** Keep fixed fixture baseline and separate actual execution, route qualification and live quote evidence.

**Acceptance and floor.** Run candidate tests for direct/inverse/cross, target rounding, date mismatch and hedge forward fallback as separately identifiable outcomes.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
