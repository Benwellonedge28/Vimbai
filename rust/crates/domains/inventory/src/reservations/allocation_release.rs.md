<!-- Allocation release evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation release evidence under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Releasing a confirmed hold does not add physical stock.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Allocation release evidence
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant allocation release evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing allocation release evidence.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedAllocationReleaseEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Releasing a confirmed hold does not add physical stock. Confirm no physical, payment, or posting effects.
