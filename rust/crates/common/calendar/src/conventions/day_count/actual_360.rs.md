# conventions/day_count/actual_360.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is one of the choices of `DayCount` in `conventions/day_count/convention.rs`.

<!-- Actual/360 exact day-count fraction; planned design only, no implementation claimed. -->

# Ownership

This file owns returning exact actual-days divided by 360 under the declared boundary convention.

# Does not own

This file does not own rounding money, interest recognition or posting.

# Invariants

Keep exact rational and basis identity; no neighboring convention substitution when unavailable.

# Integration

~~~text
Qualified actual day interval
   ↓
Actual/360 exact day-count fraction
   ↓
Financial Math convention adapter
~~~

# Scalability

Page independent requests and bound exact work.

# Determinism

Pin inclusivity, calendar and method edition.

# Resource safety

Reject unknown dates and integer overflow.

# Errors

UnsupportedDateRange and UnqualifiedBasis differ.

# Serialization

Store numerator, denominator, Calendar revision and exact fraction.

# Testing

**Proposed; NotRun.** 30 approved actual days yields 30/360 = 1/12 exactly.
