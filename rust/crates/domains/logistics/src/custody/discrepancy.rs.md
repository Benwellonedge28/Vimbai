<!-- Custody variance record; planned design only, no implementation claimed. -->

# Ownership

This file owns custody variance record under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Of ten dispatched, two not received and one unaccepted need separate reasons.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Custody variance record
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant discrepancy evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing custody variance record.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedDiscrepancyEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Of ten dispatched, two not received and one unaccepted need separate reasons. Confirm no physical, payment, or posting effects.
