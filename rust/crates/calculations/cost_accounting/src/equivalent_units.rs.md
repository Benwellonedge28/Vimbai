# Equivalent-unit cost models

Pinned source: [rust/crates/calculations/cost_accounting/src/equivalent_units.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/equivalent_units.rs). Git blob `aa39d97705a2a24c8100af224fe3b26f44a1edf9`.

**Observed at the pin.** Separates materials/conversion; weighted average blends opening costs, FIFO isolates current; zero equivalent denominator gives zero rate.

**Implementation and preservation contract.** Keep legacy float allocation, no stock or posting authority.

**Acceptance and floor.** Weighted fixture material50000/11000 conversion4.2; FIFO4.5 and40000/9600; zero denominator independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
