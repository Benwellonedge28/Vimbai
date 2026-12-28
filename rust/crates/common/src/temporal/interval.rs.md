# temporal/interval.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A period of dates has both its first and its last day in it. A span between two moments does not have its end in it.

| Rule | Where it is tested |
| --- | --- |
| Two months in a row leave no day out and share none | `two_months_in_a_row_leave_no_day_out_and_share_none` |
| The same days can be given by the day after the last | `the_same_days_can_be_given_by_the_day_after` |
| An end before the start is refused | `an_end_before_the_start_is_refused` |

<!-- Common interval contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/temporal/interval.rs` responsibility in the Common design. Validate closed/open correspondences and use explicit interval bounds so adjoining intervals do not double count. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Validate closed/open correspondences and use explicit interval bounds so adjoining intervals do not double count. Validate applicable `CivilDate, Instant, Offset, Duration, TemporalContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Supplied date/time input and explicit clock context
   ↓
Common interval contract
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

**Proposed; NotRun.** **Temporal / NotRun.** A timestamp without offset where an absolute instant is required stays ambiguous. A declared local civil date remains a date. Fixed-clock rerun yields the same instant without sampling system time. Verify the interval result tracks its own scoped evidence; an unavailable owner result stays unresolved.
