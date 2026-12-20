<!-- Arrival evidence record; planned design only, no implementation claimed. -->

# Ownership

This file owns arrival evidence record under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Certify eight arrived without certifying seven as accepted absent owner evidence.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Arrival evidence record
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant arrival confirmation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing arrival evidence record.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedArrivalConfirmationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Certify eight arrived without certifying seven as accepted absent owner evidence. Confirm no physical, payment, or posting effects.
