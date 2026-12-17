# Single-factor allocation estimate

Pinned source: [rust/crates/calculations/cost_accounting/src/limiting_factor.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/limiting_factor.rs). Git blob `1db5f017d0d8f5f31ce8d48aa7bf0d4841f6b9d7`.

**Observed at the pin.** analyze_limiting_factor ranks contribution per positive factor and caps by remaining capacity over factor and demand; nonpositive factor takes demand.

**Implementation and preservation contract.** Keep legacy arithmetic and require separately qualified inputs for an operational plan. No reservation/production effect.

**Acceptance and floor.** Capacity10 factor2 demand10 yields5 if ranked first; zero-factor case separately and equal rank input order.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
