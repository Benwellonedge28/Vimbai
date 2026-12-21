<!-- Administrative lineage for merged consignment identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative lineage for merged consignment identifiers.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Never count original qualified receipt twice after merge.

# Integration

~~~text
Qualified logistics evidence for merge
   ↓
Administrative lineage for merged consignment identifiers
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped merge references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing merge and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing merge evidence.

# Errors

MissingMergeEvidence, ScopeMismatch.

# Serialization

Encode administrative lineage for merged consignment identifiers with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Replaying accepted seven after merge still shows seven once.
