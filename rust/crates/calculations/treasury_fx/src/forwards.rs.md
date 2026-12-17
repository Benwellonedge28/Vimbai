# Forward book compatibility metrics

Pinned source: [rust/crates/calculations/treasury_fx/src/forwards.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/forwards.rs). Git blob `0ee19b7f632daf0205f445b911e1ca4d88e5e218`.

**Observed at the pin.** analyze_forward_contracts uses notional times forward-minus-spot, half-year sensitivity; delta repeats value; hedge_ratio absolute net mark over notional.

**Implementation and preservation contract.** Keep assumptions and labels distinct from authoritative valuation or coverage.

**Acceptance and floor.** Offsetting +250000 and −250000, zero-notional ratio and delta/value parity.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
