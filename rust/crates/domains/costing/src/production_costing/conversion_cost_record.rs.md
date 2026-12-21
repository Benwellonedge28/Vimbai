<!-- Conversion activity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for conversion activity evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope verified activity denominator and approved conversion cost inputs; don't substitute unsupported standard

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Conversion activity evidence
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 84000 against28000 measured hours yields3/hour, zero undefined
