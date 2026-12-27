# holidays/resolution/precedence.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Which holiday is kept on which day is worked out in one place, `business_days/business_calendar.rs`. Two holidays on one day are both kept there.

<!-- Calendar precedence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the precedence contract in Calendar `holidays/resolution`. Planned Rust target: `src/holidays/resolution/precedence.rs`. See pinned Calendar design at source line 605. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use declared rule order, require clear authority and no equal-priority contradictory activation. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Applicable holiday and override evidence
   ↓
Calendar precedence contract
   ↓
Qualified holiday evaluation
~~~

# Scalability

No semantic limit is imposed on eligible holidays/resolution records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by qualified nominal date, policy precedence and stable occurrence identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound searches to approved finite coverage and explicit work budget; do not loop across unknown periods.

# Errors

Use typed CoverageMissing / ConflictingRule / NoEligibleDay / UnsupportedConvention outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `date`, `source_ref`, `scope`, `precedence`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata. Verify the precedence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
