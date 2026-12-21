<!-- Condition disposition per line; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for condition disposition per line.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

attach qualified decision to exact receipt and unit identity, no repeat or blanket eligibility

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Condition disposition per line
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** One unresolved condition leaves1 held and3 order units unaccepted
