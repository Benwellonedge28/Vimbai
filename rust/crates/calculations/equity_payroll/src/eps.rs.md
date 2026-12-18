# Basic continuing and diluted EPS

Pinned source: [rust/crates/calculations/equity_payroll/src/eps.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/eps.rs). Git blob `d40d54944e4f6ea925314de2bfb7200ace584aa7`.

**Observed at the pin.** calculate_eps verifies denominators and models dilution through treasury-stock method; continuing profit excludes discontinued operations.

**Implementation and preservation contract.** Preserve truncation and anti-dilution floors; do not imply assurance or issue shares.

**Acceptance and floor.** Zero shares, out-of-money options, truncation and continuing versus total profit.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
