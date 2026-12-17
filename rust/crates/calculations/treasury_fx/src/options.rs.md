# Black-Scholes portfolio estimate

Pinned source: [rust/crates/calculations/treasury_fx/src/options.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/options.rs). Git blob `51e7d33cd97bbd36fcf8a98419bf62ef940157fa`.

**Observed at the pin.** price_options models call/put price, intrinsic and portfolio Greeks, guarded average premium and warning thresholds.

**Implementation and preservation contract.** Preserve model domains, aggregation and legacy branches; no live pricing guarantee or trade effect.

**Acceptance and floor.** At-the-money boundary, put/call opposite delta, empty portfolio premium guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
