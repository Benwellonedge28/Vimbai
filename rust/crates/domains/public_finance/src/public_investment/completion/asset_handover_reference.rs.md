<!-- Asset handover separate from progress; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for asset handover separate from progress.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require asset owner's scoped receipt; neither funded milestone nor completed milestone proves handover

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Asset handover separate from progress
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

**Proposed; NotRun.** 3 approved/2 accepted does not imply asset receipt
