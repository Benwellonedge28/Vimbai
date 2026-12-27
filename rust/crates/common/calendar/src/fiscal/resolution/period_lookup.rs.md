# fiscal/resolution/period_lookup.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The period a day is in.

| Rule | Where it is tested |
| --- | --- |
| December is the sixth period of a year from July | `december_is_the_sixth_period_of_a_year_from_july` |

<!-- Edition-qualified fiscal period lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving a civil date to an explicitly published fiscal interval.

# Does not own

This file does not own closing a ledger or computing statutory deadlines.

# Invariants

One qualified policy edition maps a date to one eligible period, including authorized extra week placement.

# Integration

~~~text
Date, fiscal policy and reference cutoff
   ↓
Edition-qualified fiscal period lookup
   ↓
Fiscal period adapter
~~~

# Scalability

Index immutable periods by scope and range.

# Determinism

Freeze edition and applicable extra-week rule.

# Resource safety

Do not supply estimated periods on incomplete coverage.

# Errors

UnknownPeriod, Overlap and PolicyMissing differ.

# Serialization

Store fiscal year and period IDs, date and policy edition.

# Testing

**Proposed; NotRun.** Week 53 belongs to last period exactly once under approved 4-4-5 fixture.
