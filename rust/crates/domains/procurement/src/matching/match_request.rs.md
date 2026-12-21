<!-- Match scope input; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for match scope input.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

freeze accepted receipt references, invoice and order editions before eligibility

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Match scope input
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** Bill25 and accepted9 ×2.50 supports22.50, no approval from dispatch
