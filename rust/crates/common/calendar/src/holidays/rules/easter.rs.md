# holidays/rules/easter.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

So many days from Easter, as Western or as Orthodox churches reckon it. The caller says which. Both were compared with another program for every year from 1583 to 4099 on 2026-12-27, with no difference.

| Rule | Where it is tested |
| --- | --- |
| Easter is on the days it was and will be | `easter_is_on_the_days_it_was_and_will_be` |
| It is always a Sunday, and the Western one from 22 March to 25 April | `easter_is_always_a_sunday_and_the_western_one_between_22_march_and_25_april` |
| Good Friday follows it, and years before 1583 have none | `good_friday_follows_easter_and_years_before_the_calendar_have_none` |

<!-- Calendar easter contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the easter contract in Calendar `holidays/rules`. Planned Rust target: `src/holidays/rules/easter.rs`. See pinned Calendar design at source line 596. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Select owner-approved calculation tradition and data/rule edition, not one universal date. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Registered dated holiday definitions
   ↓
Calendar easter contract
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

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the easter result tracks its own scoped evidence; an unavailable owner result stays unresolved.
