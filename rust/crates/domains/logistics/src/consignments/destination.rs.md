<!-- Administrative destination binding by exact custody identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative destination binding by exact custody identity.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not join custodian by equivalent aggregate quantities.

# Integration

~~~text
Qualified logistics evidence for destination
   ↓
Administrative destination binding by exact custody identity
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped destination references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing destination and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing destination evidence.

# Errors

MissingDestinationEvidence, ScopeMismatch.

# Serialization

Encode administrative destination binding by exact custody identity with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Swap custodians at same totals and reject candidate promotion.
