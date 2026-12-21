<!-- Short receipt case; planned design only, no implementation claimed. -->

# Ownership

This file owns short receipt case under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Nine dispatched and eight arrived leave one arrival discrepancy, not an acceptance adjustment.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Short receipt case
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant short receipt evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing short receipt case.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedShortReceiptEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Nine dispatched and eight arrived leave one arrival discrepancy, not an acceptance adjustment. Confirm no physical, payment, or posting effects.
