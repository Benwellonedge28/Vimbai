<!-- Observed lot references; planned design only, no implementation claimed. -->

# Ownership

This file owns observed lot references under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

An observed batch ID stays distinct from a qualifying accepted stock lot.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Observed lot references
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant batch capture evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing observed lot references.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedBatchCaptureEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: An observed batch ID stays distinct from a qualifying accepted stock lot. Confirm no physical, payment, or posting effects.
