# temporal/offset.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The distance of a local clock from UTC, and the local time it belongs to. An offset is not a time zone. Finding the offset from a time zone, and
saying what to do when the clocks change, belong to the calendar crate.

| Rule | Where it is tested |
| --- | --- |
| A place ahead of UTC reaches the same clock time earlier | `a_place_ahead_of_utc_reaches_the_same_clock_time_earlier` |
| 24:00, a leap second and an offset of a day or more are refused | `impossible_times_and_offsets_are_refused` |

<!-- Common offset contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/temporal/offset.rs` responsibility in the Common design. Preserve numeric UTC offset when supplied and distinguish it from a timezone rule identity; no automatic gap/fold disambiguation. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Preserve numeric UTC offset when supplied and distinguish it from a timezone rule identity; no automatic gap/fold disambiguation. Validate applicable `CivilDate, Instant, Offset, Duration, TemporalContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Supplied date/time input and explicit clock context
   ↓
Common offset contract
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

**Proposed; NotRun.** **Temporal / NotRun.** A timestamp without offset where an absolute instant is required stays ambiguous. A declared local civil date remains a date. Fixed-clock rerun yields the same instant without sampling system time. Verify the offset result tracks its own scoped evidence; an unavailable owner result stays unresolved.
