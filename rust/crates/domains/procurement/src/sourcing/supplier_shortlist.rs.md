<!-- Shortlist review evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for shortlist review evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

store qualified contenders including ties, don't discard or auto-select under unspecified rule

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Shortlist review evidence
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

**Proposed; NotRun.** Equal scores remain two candidates and decision review required
