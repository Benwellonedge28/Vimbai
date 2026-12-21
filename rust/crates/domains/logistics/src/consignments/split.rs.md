<!-- Administrative split lineage across dispatch and acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative split lineage across dispatch and acceptance.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Splits cannot create extra accepted quantity.

# Integration

~~~text
Qualified logistics evidence for split
   ↓
Administrative split lineage across dispatch and acceptance
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped split references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing split and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing split evidence.

# Errors

MissingSplitEvidence, ScopeMismatch.

# Serialization

Encode administrative split lineage across dispatch and acceptance with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Split accepted seven into four and three, preserve original dispatch ten.
