<!-- Advisory rate shocks; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for advisory rate shocks.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

apply approved projection rate to appropriate native pair only, not finalized values or spending authority

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Advisory rate shocks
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

**Proposed; NotRun.** 100 USD/100 EUR at approved1.20 shows projected220, preserves native
