# holidays/rules/calendar_reference.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A holiday on a day of another calendar, such as 1 Shawwal or 1 Meskerem, or so many days from it. A common year can have none, one or two.

| Rule | Where it is tested |
| --- | --- |
| A holiday follows the other calendar | `a_holiday_follows_the_other_calendar` |
| A day no year has is refused | `a_day_no_year_has_is_refused` |

<!-- Calendar calendar reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calendar reference contract in Calendar `holidays/rules`. Planned Rust target: `src/holidays/rules/calendar_reference.rs`. See pinned Calendar design at source line 598. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve exact eligible base variant and rule edition. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Registered dated holiday definitions
   ↓
Calendar calendar reference contract
   ↓
Holiday occurrence generation
~~~

# Scalability

No semantic limit is imposed on eligible holidays/rules records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `rule_ref`, `edition`, `basis`, `date`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the calendar reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
