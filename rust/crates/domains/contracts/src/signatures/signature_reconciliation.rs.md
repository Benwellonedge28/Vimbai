<!-- Same-edition signature parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for same-edition signature parity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compare approved and signed basis independently; sufficient signature alone doesn't create activation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Same-edition signature parity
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

**Proposed; NotRun.** Approval A, signature B fails even when amounts agree
