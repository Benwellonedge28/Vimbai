<!-- Reopening scope and authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reopening scope and authority.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

reopen against original version and independent current approval, no invisible rate/quantity edits

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reopening scope and authority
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

**Proposed; NotRun.** Historical R1 approval can't qualify materially changed R2 open state
