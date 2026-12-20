# Business civil date arithmetic

Pinned source: [rust/crates/common/src/dates.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/dates.rs). Git blob `c6a2e8b74659c24ef1981631cfe21b09d854d615`.

**Observed at the pin.** day_of/month_of read written calendar prefixes independently of instant_of; days_between, date_after and date_of count calendar days.

**Implementation and preservation contract.** Preserve civil and instant distinctions, no inferred fiscal cut or timezone from date-only operation.

**Acceptance and floor.** Leap-day boundary, negative difference, suffix with timezone, and invalid date versus epoch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Qualified instant and civil-date separation

### Ownership

This file owns date/instant parsing result and boundary semantics.

### Does not own

This file does not own choosing ledger period, timezone rules for a Book, or sampling runtime time.

### Invariants

Legacy instant_of accepts numeric epoch and permissive date/time parsing. Qualified absolute instant requires explicit UTC offset or a specified epoch unit with lossless representation. A civil date without clock and offset is not midnight UTC; local wall times without required context are ambiguous. Reject invalid component text instead of replacing it with zero.

### Integration

~~~text
Typed civil or absolute temporal input and parser policy
   ↓
Qualified instant and civil-date separation
   ↓
Period, scheduling and reporting users
~~~

### Scalability

Parse bounded fields and expose range/precision refusal rather than truncating times.

### Determinism

Inputs include timezone/offset policy where needed and reproduce without a system clock.

### Resource safety

Use checked component bounds and exact timestamp representation under the qualified profile.

### Errors

InstantOffsetRequired, TemporalRangeExceeded, InvalidTimeComponent.

### Serialization

Semantic tag date/instant, explicit unit or offset and original normalized representation.

### Testing

**Proposed; NotRun.** 2026-01-31 stays a civil date. Offset-free local timestamp does not qualify as an instant; equivalent offset-bearing representations compare equal.
