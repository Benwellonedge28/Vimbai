<!-- Contract amount evidence-only fact; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for contract amount evidence-only fact.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

exact operative term and scope separate from independently settled or posted owner outcomes

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Contract amount evidence-only fact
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

**Proposed; NotRun.** USD100 term no match to equal foreign currency observation
