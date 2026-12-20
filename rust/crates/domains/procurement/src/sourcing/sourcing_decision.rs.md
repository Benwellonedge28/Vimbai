<!-- Sourcing decision original effect; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for sourcing decision original effect.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

original authorization and decision digest identify one effect; changed same-ID payload conflicts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Sourcing decision original effect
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

**Proposed; NotRun.** Lost ACK retrieves original issuance decision; supplier mismatch blocks parity
