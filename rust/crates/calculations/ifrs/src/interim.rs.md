# Synthetic interim statements

Pinned source: [rust/crates/calculations/ifrs/src/interim.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/interim.rs). Git blob `19f9ff01d831183a91bb2d4ec722dc3612316101`.

**Observed at the pin.** prepare scales preset revenue with period number and builds fixed ratios; same current/YTD output and fixed cash200000; comparison balance sheet absent.

**Implementation and preservation contract.** Preserve compatibility output without promoting to ledger or filing evidence; year_to_date helper remains distinct.

**Acceptance and floor.** Period2 revenue twice period1; comparatives do not invent missing balance sheet; fixed net cash preserved as placeholder.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
