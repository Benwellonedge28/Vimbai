<!-- Verified application or correction required; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for verified application or correction required.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

propose adjustment as read-only candidate; never reduce assessed amount on bank observation alone

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Verified application or correction required
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** Verified collection30 but unapplied means 100 receivable unchanged
