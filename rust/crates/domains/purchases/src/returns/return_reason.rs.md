<!-- Return reason classification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for return reason classification.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

structured reason supports trace, not automatic approval, credit or refunded cash

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Return reason classification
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

**Proposed; NotRun.** Reason on2 requested lines doesn't prove supplier received more than1
