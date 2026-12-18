# Partner lifecycle journal proposals

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership_changes.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership_changes.rs). Git blob `dae37433c03a7e140183c9cc5d274e085aad3685`.

**Observed at the pin.** record_retirement includes goodwill in payable; record_death only capital/current account; record_admission omits zero lines.

**Implementation and preservation contract.** Keep distinct amount composition and labels. Proposal never proves posting or entity authority.

**Acceptance and floor.** Retirement with/without goodwill, death scope limited to stated balances, omit zero lines on admission.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
