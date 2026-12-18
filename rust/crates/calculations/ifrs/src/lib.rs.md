# IFRS named pure facade

Pinned source: [rust/crates/calculations/ifrs/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lib.rs). Git blob `94617c9b8b772ae61e4735b145576c2aa7a3ace2`.

**Observed at the pin.** Exports eight modules and helpers; JSON lease wrappers use lease management compatibility module; provisions wrapper delegates to provisions.

**Implementation and preservation contract.** Preserve exported symbols and error/result passthrough; no mounted route or standards qualification inferred.

**Acceptance and floor.** Compare each wrapper against direct module with valid/malformed inputs; do not redirect older wrapper silently to measure_lease_liability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
