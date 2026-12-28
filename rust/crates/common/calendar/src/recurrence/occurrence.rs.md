# recurrence/occurrence.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is part of `recurrence/recurrence_rule.rs`.

<!-- Nominal occurrence identity survives adjusted dates; planned design only, no implementation claimed. -->

# Ownership

This file owns nominal occurrence ID and separate shifted day.

# Does not own

This file does not own choosing adjustment policy or dispatching jobs.

# Invariants

Two nominal occurrences moved to the same business day remain two identities and no automatic merge. Changed series revision does not alter old occurrence identities.

# Integration

~~~text
Versioned recurrence expansion
   ↓
Nominal occurrence identity survives adjusted dates
   ↓
Schedule reconciliation
~~~

# Scalability

Stream stable occurrence IDs without count cap.

# Determinism

Identity uses series revision and nominal key, not page or adjusted day.

# Resource safety

Checked exact date arithmetic.

# Errors

SeriesEditionMissing, NominalKeyConflict.

# Serialization

Series/revision, nominal key and adjusted date.

# Testing

**Proposed; NotRun.** Two slots shift to same day yet remain distinct after paging and re-encoding.
