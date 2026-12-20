<!-- Scoped resource conflict check; planned design only, no implementation claimed. -->

# Ownership

This file owns classify incompatible resource mutations.

# Does not own

This file does not own granting authority or applying work.

# Invariants

Two conflicting operations in same window cannot both commit; a disjoint operation remains independently eligible.

# Integration

~~~text
Frozen scoped resource window and two intents
   ↓
Scoped resource conflict check
   ↓
Command guard
~~~

# Scalability

Serialize only intersecting resource slices.

# Determinism

Pin revision and deterministic conflict classification.

# Resource safety

Unknown result is not available capacity.

# Errors

Conflict, OutcomeUnknown.

# Serialization

Record stable contender IDs and exact windows.

# Testing

**Proposed; NotRun.** Replay fixed seeds verifies one admitted conflicting operation at most.
