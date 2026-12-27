# holidays/substitution.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whether a holiday on a day of rest is kept on another day as well: never, on the next working day (always, or only from one weekday), or on the nearest.

| Rule | Where it is tested |
| --- | --- |
| A holiday on a Sunday is kept on the next free day | `a_holiday_on_a_sunday_is_kept_on_the_next_free_day` in `business_days/business_calendar.rs` |

<!-- Calendar substitution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the substitution contract in Calendar `holidays`. Planned Rust target: `src/holidays/substitution.rs`. See pinned Calendar design at source line 587. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Record replacement and whether original remains closed; do not duplicate calendar effect. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Authorized closure and observance data
   ↓
Calendar substitution contract
   ↓
Working-day resolver
~~~

# Scalability

No semantic limit is imposed on eligible holidays records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `holiday_ref`, `jurisdiction_ref`, `date`, `observance`, `source_rev`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the substitution result tracks its own scoped evidence; an unavailable owner result stays unresolved.
