<!-- Exception category observation; planned design only, no implementation claimed. -->

# Ownership

This file owns exception category observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Classifying missing stock does not prove refund.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Exception category observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant classification evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing exception category observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedClassificationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Classifying missing stock does not prove refund. Confirm no physical, payment, or posting effects.
