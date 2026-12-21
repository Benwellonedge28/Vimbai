<!-- Qualified receivable proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified receivable proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

owner application and exact currency required before resolving claims, not numerical match

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified receivable proof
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

**Proposed; NotRun.** USD100 terms and same label in foreign currency no settlement
