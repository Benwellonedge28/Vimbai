# Grant measurement modeling

Pinned source: [rust/crates/calculations/ifrs/src/share_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/share_based.rs). Git blob `62d9b81087b6c0b6a5b4d4bba241368e82ec53af`.

**Observed at the pin.** calculate_share_based_payment distinguishes cash and equity, floors cash intrinsic at zero and guards zero or at/above exercise dilution; fair value calculation floats and rounds.

**Implementation and preservation contract.** Preserve grant and precision boundary, no grant approval, legal obligation or settlement from model.

**Acceptance and floor.** Above-spot exercise yields zero cash intrinsic, at-the-money gives no dilution; pin final cents separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
