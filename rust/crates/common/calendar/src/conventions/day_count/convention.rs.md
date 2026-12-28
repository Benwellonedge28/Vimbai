# conventions/day_count/convention.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Every way of counting that needs no list of working days, as the choices of `DayCount`. The contract names one; there is no usual one. The answer is an exact fraction of a year, and no money is worked out here.

| Rule | Where it is tested |
| --- | --- |
| Days over 360, over 365, and without 29 February | `days_are_counted_over_360_or_365` |
| When a year has 366 days depends on how often interest is paid | `a_year_of_366_depends_on_how_often_interest_is_paid` |
| The five ways of 30-day months differ at the ends of months | `months_of_30_days_differ_at_their_ends` |

<!-- Calendar convention contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the convention contract in Calendar `conventions/day_count`. Planned Rust target: `src/conventions/day_count/convention.rs`. See pinned Calendar design at source line 642. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve exact applicable named definition, rejecting unsupported basis. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Approved conventions and compatible periods
   ↓
Calendar convention contract
   ↓
Exact year fraction inputs
~~~

# Scalability

No semantic limit is imposed on eligible conventions/day count records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `convention_ref`, `start`, `end`, `reference_period`, `factor`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the convention result tracks its own scoped evidence; an unavailable owner result stays unresolved.
