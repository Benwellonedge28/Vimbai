# business_days/business_calendar.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One business: its week and every change of it, its holidays, and the days it opens all the same. A day it opens all the same wins over a holiday, and a holiday over a day of rest.

| Rule | Where it is tested |
| --- | --- |
| A holiday of the moon is expected until its day is announced, and the announced day takes its place | `a_holiday_of_the_moon_is_expected_until_its_day_is_announced` |
| A day is a working day, a day of rest, a holiday, or open all the same, and the reason is told | `a_week_and_holidays_say_what_each_day_is` |
| A holiday that moves goes to the next day that is free, and its own day stays a holiday | `a_holiday_on_a_sunday_is_kept_on_the_next_free_day` |
| The nearest day may be in the year before | `a_holiday_moved_to_the_nearest_day_may_be_kept_the_year_before` |
| Where every day is worked, nothing moves | `a_business_that_works_on_sundays_moves_nothing` |
| The week can change, and days before keep theirs | `a_week_can_change_and_days_before_keep_theirs` |
| A holiday can have a first and a last year | `a_holiday_is_kept_only_in_its_years` |

<!-- Calendar business calendar contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the business calendar contract in Calendar `business_days`. Planned Rust target: `src/business_days/business_calendar.rs`. See pinned Calendar design at source line 611. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Evaluate explicit week, closures and overrides with deterministic precedence. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Versioned working-day and holiday definitions
   ↓
Calendar business calendar contract
   ↓
Business-day calculations
~~~

# Scalability

No semantic limit is imposed on eligible business days records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `calendar_ref`, `edition`, `date`, `working_intervals`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the business calendar result tracks its own scoped evidence; an unavailable owner result stays unresolved.
