<!-- Separate timing discrepancy from settled; planned design only, no implementation claimed. -->

# Ownership

This file owns Named discrepancy.

# Does not own

This file does not own Declaring bank or AP applied.

# Invariants

Provider-cleared observed outside qualified cut stays an observation.

# Integration

~~~text
Statement and Ledger dates
   ↓
Separate timing discrepancy from settled
   ↓
Review
~~~

# Scalability

Page differences.

# Determinism

Pin effective and observed dates.

# Resource safety

No inferred posting.

# Errors

UnqualifiedTiming.

# Serialization

Dates and source IDs.

# Testing

**Proposed; NotRun.** USD100 cleared but not proof of settlement.
