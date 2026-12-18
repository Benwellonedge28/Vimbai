# Historical formula inventory

Pinned source: [rust/crates/calculations/capital_valuation/src/queued.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/queued.rs). Git blob `10c4a5d53cee18077cb06dfc71431087c64b7491`.

**Observed at the pin.** Commentary records historical formula families and ownership, without callable calculation.

**Implementation and preservation contract.** Treat queued labels as historical, independently pin exports and routes, no new formula owner.

**Acceptance and floor.** Confirm no callable entrypoint originates here; cross-check active owner when packaging a feature.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).
