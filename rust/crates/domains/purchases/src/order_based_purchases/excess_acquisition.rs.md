<!-- Excess units are provisional; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for excess units are provisional.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

acquisition beyond approved line remains disputed/provisional, not auto-added to accepted scope

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Excess units are provisional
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

**Proposed; NotRun.** Fixture12 ordered and10 received remains partial; accepted9 only
