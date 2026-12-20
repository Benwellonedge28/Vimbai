<!-- Purpose-restricted grant fund; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for purpose-restricted grant fund.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved grant programme identity and eligible disposition must stay scoped, actual receipt independently verified

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Purpose-restricted grant fund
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

**Proposed; NotRun.** 60 allocated lacks recipient receipt => unconfirmed, 10 still unassigned
