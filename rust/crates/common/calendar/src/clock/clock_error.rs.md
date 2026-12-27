# clock/clock_error.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Only Common reads a clock. The clock of the system and one that is given are in `vimbai_common::temporal::clocks`.

<!-- Calendar clock error contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the clock error contract in Calendar `clock`. Planned Rust target: `src/clock/clock_error.rs`. See pinned Calendar design at source line 577. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Separate unavailable, overflow, prior-to-epoch limitation and uncertain clock reading. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Injected observation source
   ↓
Calendar clock error contract
   ↓
Temporal stamping callers
~~~

# Scalability

No semantic limit is imposed on eligible clock records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `instant`, `time_scale`, `quality`, `error_bound`, `source_ref`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Civil arithmetic, interval and clock compatibility (NotRun).** Using proleptic Gregorian fixture and positive month step, 2024-01-31 plus one month with explicit clamp resolves 2024-02-29; reject policy yields InvalidDay. The half-open interval [Jan 31, Feb 29) excludes Feb 29. At integer representability edge, report overflow rather than wrap. Inject unavailable clock: preserve legacy adapter response but qualified observation is unavailable, not the epoch. Verify the clock error result tracks its own scoped evidence; an unavailable owner result stays unresolved.
