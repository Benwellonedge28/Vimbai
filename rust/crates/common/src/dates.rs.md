# Business civil date arithmetic

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

New on 2026-12-26: `years_through`, the years from the start of one day to the end of another.

| Rule | Where it is tested |
| --- | --- |
| A period that is closed has one name: `2026-11`, or `2026-07-15/2026-08-14`; never more than 31 days | `a_period_has_one_name` |
| Whole years go from birthday to birthday, and a part is counted in the days of its own year | `years_are_counted_from_birthday_to_birthday` |
| Days are counted the way a calendar counts them | `days_are_counted_the_way_a_calendar_counts_them` |
| A record is in a period by its day, not by the time that was sent with it | `a_period_holds_its_first_and_its_last_day_however_they_are_written` |
| A day the calendar does not have is not a date. Until 2026-12-27 31 February was read as 3 March | `something_that_is_not_a_date_has_no_day` |
| A clock or an offset that cannot be read gives no moment. Until 2026-12-27 `09:xx` was read as nine o'clock | `an_instant_is_seconds_and_text_reads_to_the_same_second` |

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

---

## Reconciled contract: Calendar and temporal arithmetic contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Calendar and temporal arithmetic contract

Status: D2 candidate; proposed interfaces, not implemented. Source: rust/crates/common/src/dates.rs; blob a14eab1a66d9e8538b0ded244166df2c9a36b1c8; complete source and tests inspected at 0801fdb6807c99f985a6a8ace878cf9de42345c6.

### Authority and observed behaviour
Own civil-date parsing, conversion and checked calendar arithmetic, not trusted clock acquisition (clock.rs), fiscal policy selection or authorization. day_of reads ten bytes and accepts days 1–31 regardless of month; instant_of accepts f64 including nonfinite values, defaults malformed clock fields and offsets to zero; date_after/date_of use unchecked arithmetic; month helpers fall back to epoch or 31 days. written_at casts float to integer and drops fractional seconds. Existing tests cover ordinary leap dates and offsets, not these failures.

### Proposed interface
Private validated CivilDate { year, month, day }, Instant { epoch_seconds: i64, nanos: u32 }, CalendarRevision, FiscalPeriodId and DateError { Syntax, InvalidDay, InvalidOffset, AmbiguousLocalTime, NonexistentLocalTime, OutOfRange, UnsupportedCalendar, BudgetExceeded }. parse_date(&str)->Result<CivilDate,DateError>; parse_instant(&str)->Result<Instant,DateError>; add_days(date,delta)->Result<CivilDate,DateError>; days_between(a,b)->Result<i64,DateError>; period_for(date,calendar_snapshot)->Result<FiscalPeriodId,DateError>. Date-only values never implicitly become instants. Fiscal policy owns period boundaries; timezone resolution uses versioned local timezone data, explicit fold/gap policy. No network dependency.

### Algorithm and invariants
Validate ASCII grammar and entire input; month length from Gregorian leap rule (divisible by four except centuries unless divisible by 400). Use checked widened intermediates for civil-day conversion and inverse; reject outside representable range, never saturate. Extended years require a versioned grammar. Parse fractional seconds as integer digits, reject excess precision unless explicit conversion policy. Require explicit offset for instant input; validate offset hours/minutes and seconds; reject leap seconds until a versioned policy supports them. Subtract offset with checked arithmetic. Use Euclidean division for negative epochs. Month arithmetic operates on year/month fields, not approximate seconds. Month-end recurrence requires explicit clamp/skip/error policy. Fiscal calendars may have irregular periods; resolve against immutable approved nonoverlapping intervals, never assume Gregorian month equals fiscal period.

### Integration, security and migration
FX uses validated effective dates; ledger ageing uses civil dates and a pinned calendar; authentication uses trusted clock evidence, not user dates. Preserve original legacy text and parse revision; quarantine invalid persisted dates, never rewrite posted transactions silently. Legacy f64 bridge is explicitly lossy and prohibited for authorization or canonical audit timestamps. Limit input bytes and calendar lookup work by deployment budget; reject before allocation. Pure functions are deterministic and thread-safe; no shared mutable state. Errors expose stable codes, not raw confidential payloads. Backup includes calendar and timezone revisions; restore must reproduce historical periods. Safe Rust only for first-party implementation.

### Acceptance criteria
1. Reject February 29 in 1900 and accept in 2000.
2. Reject April 31, trailing garbage and malformed UTF-8 boundaries without panic.
3. Round-trip all supported civil days including negative epochs.
4. Reject overflow at both arithmetic extremes.
5. Reject NaN, infinity and malformed offsets.
6. Preserve fractional instant precision and offset equivalence.
7. Explicitly resolve DST folds and gaps or return error.
8. Month-end recurrence follows selected policy, including leap years.
9. Fiscal lookup reproduces historical revision after upgrade and offline restore.
10. Fuzz parsers and prove bounded resource use; no invalid input becomes epoch.

Freeze requires actual consumer inventory, calendar authority and wire schema reconciliation, nested instructions and passing conformance tests. No runtime verification performed.
