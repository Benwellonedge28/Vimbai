<!-- Stable appropriation index read; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for stable appropriation index read.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

page same scoped approved snapshots without truncating complete results

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Stable appropriation index read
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

**Proposed; NotRun.** 501 qualified items defined by original snapshot; cancellation incomplete
