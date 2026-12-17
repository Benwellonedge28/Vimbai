# Exact operations rollup with fixed compliance label

Pinned source: [rust/crates/calculations/treasury_fx/src/operations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/operations.rs). Git blob `81f5ec963ad42395a3beee3dad5e549432d6c916`.

**Observed at the pin.** analyze_treasury_operations totals exact Money inflows/outflows and flags failures/pending; compliance rate fixed .95.

**Implementation and preservation contract.** Keep deterministic totals and distinguish fixed rate from explicitly verified controls, Book state or cash movement.

**Acceptance and floor.** Large exact amount netting and vary failures around threshold while rate remains .95.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
