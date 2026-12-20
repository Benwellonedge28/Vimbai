<!-- Sales fulfilment handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for sales fulfilment handoff.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

reference exact accepted units rather than delivery alone, consumer may not over-count on retry

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Sales fulfilment handoff
   ↓
Authorized Contracts administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** 10 due with7 accepted leaves3 even if9 delivered
