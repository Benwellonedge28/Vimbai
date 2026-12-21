<!-- Receipt-to-order relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns receipt-to-order relationship under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

A qualified purchase order is evidence of intent, not possession.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Receipt-to-order relationship
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant purchase order reference evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing receipt-to-order relationship.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedPurchaseOrderReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A qualified purchase order is evidence of intent, not possession. Confirm no physical, payment, or posting effects.
