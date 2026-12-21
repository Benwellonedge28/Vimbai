<!-- No automatic excess approval; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for no automatic excess approval.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

policy for exceptions cannot silently override scope or update held/spent records

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
No automatic excess approval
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

**Proposed; NotRun.** Request40 against remaining30 blocked; no clipped partial grant
