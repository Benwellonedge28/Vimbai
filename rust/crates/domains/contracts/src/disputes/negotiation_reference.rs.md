<!-- Terms versus receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for terms versus receipts.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

identify exact settlement proposal/accepted edition without inferring money movement

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Terms versus receipts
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

**Proposed; NotRun.** Agreed30 and unrelated30 receipt remain unlinked
