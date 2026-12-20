<!-- Immutable dated reports; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for immutable dated reports.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record cut, participant set, data coverage and retirement independently; don't regenerate earlier report from latest

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Immutable dated reports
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

**Proposed; NotRun.** Original paged snapshot remains501 after arrivals
