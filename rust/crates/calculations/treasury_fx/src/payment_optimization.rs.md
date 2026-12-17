# Payment-discount optimization model

Pinned source: [rust/crates/calculations/treasury_fx/src/payment_optimization.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/payment_optimization.rs). Git blob `3b99e7a4c9a16c6dda399c370fb576949efc1791`.

**Observed at the pin.** evaluate uses Money and tests annualized cost below20 percent plus cash available; forgone opportunity remains in available discount total.

**Implementation and preservation contract.** Preserve arithmetic and boundary labels; recommended date is not payment, scheduling or verified cash.

**Acceptance and floor.** Compare below/equal20 percent, insufficient available cash and denominator guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
