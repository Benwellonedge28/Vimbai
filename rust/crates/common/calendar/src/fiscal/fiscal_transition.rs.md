# fiscal/fiscal_transition.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

From which day the years follow another rule, and whether the days left over are a short year or belong to the year before. Whether a law allows a long year is not decided here.

<!-- Fiscal extra-week boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns applying an explicit fiscal transition policy to period boundaries.

# Does not own

This file does not own Accounting period close or interpreting law.

# Invariants

An extra week belongs to one explicitly designated period; prior policy editions remain replayable.

# Integration

~~~text
Fiscal policy and epoch
   ↓
Fiscal extra-week boundary
   ↓
Period lookup
~~~

# Scalability

Index period and fiscal year without year-count cap.

# Determinism

Pin epoch, pattern and extra-week rule.

# Resource safety

Reject inverted or overlapping windows.

# Errors

Uncovered and MissingPolicy differ from invalid bounds.

# Serialization

Persist policy edition and period endpoints.

# Testing

**Proposed; NotRun.** For 4-4-5 fixture week 53 belongs to final period once.
