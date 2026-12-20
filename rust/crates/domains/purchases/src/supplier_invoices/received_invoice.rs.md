<!-- Received invoice stage separation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for received invoice stage separation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

read billed value without implying full liability, posting or transfer

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Received invoice stage separation
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** Invoice100 accepted proof75 =>75 qualified,25 unresolved
