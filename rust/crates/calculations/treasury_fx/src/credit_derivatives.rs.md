# Credit derivative approximation

Pinned source: [rust/crates/calculations/treasury_fx/src/credit_derivatives.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs). Git blob `9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef`.

**Observed at the pin.** analyze_credit_derivatives discounts maturity and models expected loss with fixed .01; CDS premium less protection, spread bps.

**Implementation and preservation contract.** Preserve distinct CDS/index outputs and labelled fixed assumptions. No verified quote or advice.

**Acceptance and floor.** CDS fixture spread difference30 positive mark, index −20 negative mark, recovery.4 echoed.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
