<!-- Administrative case severity display; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative case severity display under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Higher severity does not certify missing unit or trigger dispatch.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Administrative case severity display
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant severity evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing administrative case severity display.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedSeverityEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Higher severity does not certify missing unit or trigger dispatch. Confirm no physical, payment, or posting effects.
