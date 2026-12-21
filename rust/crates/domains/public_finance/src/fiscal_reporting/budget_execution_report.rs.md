<!-- Budget usage report proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budget usage report proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

available remains approved less separately verified held and spent usage in same cut

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Budget usage report proof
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

**Proposed; NotRun.** 100 approved with holder70 and application30 =>40 held,30 spent,30 available
