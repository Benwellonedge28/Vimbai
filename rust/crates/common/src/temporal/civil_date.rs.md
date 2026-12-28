# temporal/civil_date.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A day from 0001-01-01 to 9999-12-31, with no time and no place.

| Rule | Where it is tested |
| --- | --- |
| A day that is not on the calendar, such as 31 February, is refused | `a_day_that_is_not_on_the_calendar_is_refused` |
| Counting days agrees with walking 800 years day by day | `walking_eight_hundred_years_day_by_day_agrees_with_the_count` |
| Counting stops with an error at the ends of the calendar | `counting_days_stops_at_the_ends_of_the_calendar` |
| A date in a file is checked | `a_date_in_a_file_is_checked` |

<!-- Common civil date contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/temporal/civil_date.rs` responsibility in the Common design. Validate Gregorian civil day representation under the accepted calendar API, not a Unix timestamp; a local date remains offset-free. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Validate Gregorian civil day representation under the accepted calendar API, not a Unix timestamp; a local date remains offset-free. Validate applicable `CivilDate, Instant, Offset, Duration, TemporalContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Supplied date/time input and explicit clock context
   ↓
Common civil date contract
   ↓
Qualified temporal value
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `AmbiguousTime, OutOfRange or InvalidInterval` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `CivilDate, Instant, Offset, Duration, TemporalContext` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Temporal / NotRun.** A timestamp without offset where an absolute instant is required stays ambiguous. A declared local civil date remains a date. Fixed-clock rerun yields the same instant without sampling system time. Verify the civil date result tracks its own scoped evidence; an unavailable owner result stays unresolved.
