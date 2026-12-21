<!-- Recorded start observation only; planned design only, no implementation claimed. -->

# Ownership

This file owns recorded start observation only under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Repeated same owner evidence cannot create a second dated status event.

# Integration

~~~text
Scoped manufacturing owner or observation record
   ↓
Recorded start observation only
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant start evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing recorded start observation only.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedStartEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Repeated same owner evidence cannot create a second dated status event. Confirm no physical, payment, or posting effects.
