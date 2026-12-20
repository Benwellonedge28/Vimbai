<!-- Excess quantity case; planned design only, no implementation claimed. -->

# Ownership

This file owns excess quantity case under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Show arrival beyond ordered amount separately and wait for qualified acceptance.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Excess quantity case
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant excess receipt evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing excess quantity case.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedExcessReceiptEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Show arrival beyond ordered amount separately and wait for qualified acceptance. Confirm no physical, payment, or posting effects.
