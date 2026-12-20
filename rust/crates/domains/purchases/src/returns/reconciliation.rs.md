<!-- Return reconciliation cut; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for return reconciliation cut.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

require source scope and quantity, transport, credit and refund evidence independently

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Return reconciliation cut
   ↓
Authorized Purchases readers and qualification gate
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin exact source identity, scope, effective cut and policy revision.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped references, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** No matching bank receipt keeps refund unverified after one independently credited unit
