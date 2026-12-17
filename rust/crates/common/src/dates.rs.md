# Business civil date arithmetic

Pinned source: [rust/crates/common/src/dates.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/dates.rs). Git blob `c6a2e8b74659c24ef1981631cfe21b09d854d615`.

**Observed at the pin.** day_of/month_of read written calendar prefixes independently of instant_of; days_between, date_after and date_of count calendar days.

**Implementation and preservation contract.** Preserve civil and instant distinctions, no inferred fiscal cut or timezone from date-only operation.

**Acceptance and floor.** Leap-day boundary, negative difference, suffix with timezone, and invalid date versus epoch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
