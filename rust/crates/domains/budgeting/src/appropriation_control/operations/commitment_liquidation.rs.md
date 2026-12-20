<!-- Administrative liquidation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for administrative liquidation evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

verify application proportional to outstanding original commitment; don't post cash here

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Administrative liquidation evidence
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

**Proposed; NotRun.** 30 application moves committed70→40 and spent0→30; available unchanged
