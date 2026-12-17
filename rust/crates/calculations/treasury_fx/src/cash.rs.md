# Cash management estimates

Pinned source: [rust/crates/calculations/treasury_fx/src/cash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/cash.rs). Git blob `ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff`.

**Observed at the pin.** optimize_cash_flow floors excess, models alternatives; reconcile_bank models outstanding adjustments; calculate_liquidity_ratios uses Money and fixed burn50000.

**Implementation and preservation contract.** Preserve branches and label assumed burn and reconciliation assumptions; no actual balance verification or investment.

**Acceptance and floor.** Below-target excess0; compare missing and supplied bank balance, and ratio versus burn estimate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
