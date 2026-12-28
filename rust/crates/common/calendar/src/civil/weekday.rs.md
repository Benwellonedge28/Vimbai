# civil/weekday.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The seven days, counted from Monday as ISO 8601 does.

| Rule | Where it is tested |
| --- | --- |
| A weekday is read by its whole name | `a_weekday_is_read_by_its_whole_name` |
| Known days have their weekday | `known_days_have_their_weekday` |
| Another weekday is at most six days away | `days_to_another_weekday_are_never_more_than_six` |

<!-- Calendar weekday contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the weekday contract in Calendar `civil`. Planned Rust target: `src/civil/weekday.rs`. See pinned Calendar design at source line 394. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve within declared cycle and explicit week convention, not locale guess. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Declared calendar variants and civil components
   ↓
Calendar weekday contract
   ↓
Calendar civil coordinates
~~~

# Scalability

No semantic limit is imposed on eligible civil records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `calendar_ref`, `era`, `year`, `month`, `day`, `precision`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Civil arithmetic, interval and clock compatibility (NotRun).** Using proleptic Gregorian fixture and positive month step, 2024-01-31 plus one month with explicit clamp resolves 2024-02-29; reject policy yields InvalidDay. The half-open interval [Jan 31, Feb 29) excludes Feb 29. At integer representability edge, report overflow rather than wrap. Inject unavailable clock: preserve legacy adapter response but qualified observation is unavailable, not the epoch. Verify the weekday result tracks its own scoped evidence; an unavailable owner result stays unresolved.
