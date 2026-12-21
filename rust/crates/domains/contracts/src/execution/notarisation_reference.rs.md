<!-- External acknowledgement class; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for external acknowledgement class.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

verify authoritative operative decision rather than treating acknowledgement as notarisation approval

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
External acknowledgement class
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Externally acknowledged request but no approval stays unresolved
