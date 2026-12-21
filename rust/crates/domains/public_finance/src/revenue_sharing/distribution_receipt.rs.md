<!-- Distribution evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for distribution evidence only.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record authorised owner receipt separately from allocation decision; no public disbursement execution

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Distribution evidence only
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

**Proposed; NotRun.** Authority proof plus attachment without posting not complete
