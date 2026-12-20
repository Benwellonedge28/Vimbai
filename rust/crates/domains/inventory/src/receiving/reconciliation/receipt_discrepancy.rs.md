<!-- Difference between custody arrival and acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns difference between custody arrival and acceptance.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Arrival shortfall and hold cannot share a single reason.

# Integration

~~~text
Qualified inventory evidence for receipt discrepancy
   ↓
Difference between custody arrival and acceptance
   ↓
Scoped receiving reader
~~~

# Scalability

Read the scoped receipt discrepancy references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing receipt discrepancy and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing receipt discrepancy evidence.

# Errors

MissingReceiptDiscrepancyEvidence, ScopeMismatch.

# Serialization

Encode difference between custody arrival and acceptance with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Eight arrived and seven accepted leave one review hold.
