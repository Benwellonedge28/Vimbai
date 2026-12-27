# boundaries/month.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The first and last day of a month are in `civil/month.rs`.

<!-- Calendar month contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the month contract in Calendar `boundaries`. Planned Rust target: `src/boundaries/month.rs`. See pinned Calendar design at source line 514. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply calendar variant and exact first boundary; preserve legacy month helper separately. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Explicit anchor, calendar and scope
   ↓
Calendar month contract
   ↓
Calendar boundary resolver
~~~

# Scalability

No semantic limit is imposed on eligible boundaries records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by calendar or time scale, exact coordinate and declared endpoint order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check integer/rational arithmetic and valid representation before emitting output; never expose a partially converted value.

# Errors

Use typed InvalidComponent / IncompatibleBasis / PrecisionLoss / Overflow outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `anchor`, `calendar_ref`, `unit`, `zone_ref`, `boundary_kind`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Civil arithmetic, interval and clock compatibility (NotRun).** Using proleptic Gregorian fixture and positive month step, 2024-01-31 plus one month with explicit clamp resolves 2024-02-29; reject policy yields InvalidDay. The half-open interval [Jan 31, Feb 29) excludes Feb 29. At integer representability edge, report overflow rather than wrap. Inject unavailable clock: preserve legacy adapter response but qualified observation is unavailable, not the epoch. Verify the month result tracks its own scoped evidence; an unavailable owner result stays unresolved.
