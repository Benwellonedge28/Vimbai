<!-- Quantity observation source with exact phase and cut; planned design only, no implementation claimed. -->

# Ownership

This file owns quantity observation source with exact phase and cut.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Arrival count does not confer accepted count.

# Integration

~~~text
Qualified logistics evidence for quantity evidence
   ↓
Quantity observation source with exact phase and cut
   ↓
Scoped custody reader
~~~

# Scalability

Read the scoped quantity evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing quantity evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing quantity evidence evidence.

# Errors

MissingQuantityEvidenceEvidence, ScopeMismatch.

# Serialization

Encode quantity observation source with exact phase and cut with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** 10 dispatched 8 arrived and 7 accepted retain three metrics.
