# Buyout and super-profit goodwill

Pinned source: [rust/crates/calculations/group_accounting/src/buyout.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/buyout.rs). Git blob `899b7e12e6f901c11c2db666f02c70ca5bb1530c`.

**Observed at the pin.** settle compares payable versus agreed payment, distributes difference across normalized shares; goodwill uses average profit less return on capital times years.

**Implementation and preservation contract.** Keep difference vs gain/loss sign and zero-share handling; no payout approval or title transfer.

**Acceptance and floor.** Paying10 above payable yields gain_or_loss+10 difference−10; zero years and zero-share paths.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
