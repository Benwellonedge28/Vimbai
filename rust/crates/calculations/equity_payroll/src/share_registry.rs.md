# Share class and issue estimates

Pinned source: [rust/crates/calculations/equity_payroll/src/share_registry.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/share_registry.rs). Git blob `3bb255a47a93ff987f530c123a34a3c9ba253135`.

**Observed at the pin.** new_share_class checks voting; issue_shares caps authorized; buyback reduces issued count; capital_summary aggregates; journal helper assumes nominal one.

**Implementation and preservation contract.** Preserve compatibility while labelling assumed nominal; no actual registry update, buyer authorization or securities action.

**Acceptance and floor.** Excess issue, invalid voting right, unavailable buyback quantity and unit nominal fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
