<!-- Observed damage case; planned design only, no implementation claimed. -->

# Ownership

This file owns observed damage case under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Record one arrived but unaccepted carton without treating it as automatically written off.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Observed damage case
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant damaged receipt evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing observed damage case.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedDamagedReceiptEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Record one arrived but unaccepted carton without treating it as automatically written off. Confirm no physical, payment, or posting effects.
