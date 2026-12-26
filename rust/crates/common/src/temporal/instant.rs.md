# temporal/instant.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whole nanoseconds since 1970, never a float. Leap seconds are not counted.

| Rule | Where it is tested |
| --- | --- |
| A moment has one written form and reads back exactly | `a_moment_is_written_one_way_and_reads_back_exactly` |
| Asking for microseconds is an error when something smaller would be lost | `nothing_smaller_than_the_unit_asked_for_is_dropped` |
| A moment stays within the years 1 to 9999 | `a_moment_stays_on_the_calendar` |

<!-- Common instant contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/temporal/instant.rs` responsibility in the Common design. Represent absolute observation instant in canonical form and preserve original precision metadata when needed. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Represent absolute observation instant in canonical form and preserve original precision metadata when needed. Validate applicable `CivilDate, Instant, Offset, Duration, TemporalContext` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
Supplied date/time input and explicit clock context
   ↓
Common instant contract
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

**Proposed; NotRun.** **Temporal / NotRun.** A timestamp without offset where an absolute instant is required stays ambiguous. A declared local civil date remains a date. Fixed-clock rerun yields the same instant without sampling system time. Verify the instant result tracks its own scoped evidence; an unavailable owner result stays unresolved.
