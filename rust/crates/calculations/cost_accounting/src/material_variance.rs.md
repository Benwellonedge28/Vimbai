# Material variance and rounding

Pinned source: [rust/crates/calculations/cost_accounting/src/material_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/material_variance.rs). Git blob `60fe2562d52c9ca3d66cb11f2c756fabffee7c94`.

**Observed at the pin.** Uses standard minus actual; price uses actual quantity and usage uses standard price; total_check rounds sum of unrounded parts. Simple and full APIs label zero differently.

**Implementation and preservation contract.** Preserve shared py_round2 and zero labels, blank batch names and raw vs rounded fields; not usage or stock proof.

**Acceptance and floor.** SP5 AP6 SQ10 AQ12 gives −12 price, −10 usage, −22 total; exact equality and blank batch key cases.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
