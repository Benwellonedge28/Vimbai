# Comparable-price heuristic

Pinned source: [rust/crates/calculations/tax/src/transfer_pricing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/transfer_pricing.rs). Git blob `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9`.

**Observed at the pin.** Subtracts average comparable price from transaction, strictly below5 percent of average marks in-band; missing comparable price falls back to transaction.

**Implementation and preservation contract.** Keep adjustment sign and fallback without independently qualified comparables or compliance determination.

**Acceptance and floor.** 102000 versus100000 in band; 105000 not; missing comparable field exercises fallback.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
