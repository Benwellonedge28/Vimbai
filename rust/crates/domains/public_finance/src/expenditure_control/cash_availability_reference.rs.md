<!-- Cash scope and currency basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cash scope and currency basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

available and restricted balances shown separately, no draw inferred from availability quote

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cash scope and currency basis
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

**Proposed; NotRun.** USD100 available and EUR100 restricted remain separate no 200 total
