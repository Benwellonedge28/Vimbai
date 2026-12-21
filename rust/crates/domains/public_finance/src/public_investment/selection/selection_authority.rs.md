<!-- Administrative selection evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for administrative selection evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record independently verified current mandate and scope, not carry title across institutions or years

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Administrative selection evidence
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

**Proposed; NotRun.** A/F1 valid decision retains original evidence; later expired actor can't certify
