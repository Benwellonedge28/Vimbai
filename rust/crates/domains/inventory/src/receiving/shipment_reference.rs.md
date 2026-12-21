<!-- Read-only shipment correlation; planned design only, no implementation claimed. -->

# Ownership

This file owns read-only shipment correlation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

A reference to delivery cannot synthesize a stock acceptance operation.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Read-only shipment correlation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant shipment reference evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing read-only shipment correlation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedShipmentReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A reference to delivery cannot synthesize a stock acceptance operation. Confirm no physical, payment, or posting effects.
