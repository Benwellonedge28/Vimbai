<!-- Physical/equivalent quantity proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical/equivalent quantity proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

actual consumptions preserve physical units and independent weighted completion basis

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Physical/equivalent quantity proof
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

**Proposed; NotRun.** 10 flows sum exactly; 2WIP50% contributes1 equivalent
