<!-- Line eligibility basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for line eligibility basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bind matched accepted line, price and unit to source invoice line with discrepancies separate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Line eligibility basis
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** Nine accepted at2.50 supports22.50 against25 bill
