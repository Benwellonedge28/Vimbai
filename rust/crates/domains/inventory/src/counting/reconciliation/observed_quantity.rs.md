<!-- Counted quantity and observation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns counted quantity and observation evidence.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not replace accepted observation with future on-hand state.

# Integration

~~~text
Qualified inventory evidence for observed quantity
   ↓
Counted quantity and observation evidence
   ↓
Scoped counting reader
~~~

# Scalability

Read the scoped observed quantity references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing observed quantity and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing observed quantity evidence.

# Errors

MissingObservedQuantityEvidence, ScopeMismatch.

# Serialization

Encode counted quantity and observation evidence with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Count8 remains8 after current stock reaches13.
