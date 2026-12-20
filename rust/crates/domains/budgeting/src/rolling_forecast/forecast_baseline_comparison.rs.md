<!-- Same-basis baseline comparison check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for same-basis baseline comparison check.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require same Book, horizon, native currency and model basis before returning differences

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Same-basis baseline comparison check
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

**Proposed; NotRun.** Equal values with wrong Book fail qualified binding
