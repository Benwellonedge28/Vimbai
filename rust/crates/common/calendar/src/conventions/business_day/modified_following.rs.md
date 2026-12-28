# conventions/business_day/modified_following.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is one of the choices of `Convention` in `conventions/business_day/convention.rs`.

<!-- Modified Following month guard; planned design only, no implementation claimed. -->

# Ownership

This file owns choosing the next working date unless it crosses the month, then the previous working date.

# Does not own

This file does not own declaring holidays or statutory deadlines.

# Invariants

Preserve nominal date and ensure fallback remains in that month under the pinned calendar.

# Integration

~~~text
Calendar and adjustment request
   ↓
Modified Following month guard
   ↓
Schedule projection
~~~

# Scalability

Use indexed coverage, not open-ended search.

# Determinism

Use declared temporal edition.

# Resource safety

Check date arithmetic and stop on uncovered ranges.

# Errors

Uncovered and NoEligibleDay differ.

# Serialization

Serialize nominal and adjusted dates with policy edition.

# Testing

**Proposed; NotRun.** March 31 holiday yields April 1 Following but March 28 Modified Following in the fixture.
