<!-- Capital chronology and approval; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capital chronology and approval.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

planned dates or new edition don't inherit prior years' authority, map governed period

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capital chronology and approval
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** Approved R1 original schedule remains and R2 needs fresh clearance
