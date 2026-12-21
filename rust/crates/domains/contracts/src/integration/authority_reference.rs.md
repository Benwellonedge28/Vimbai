<!-- Cross-owner scope context; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cross-owner scope context.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

carry exact Book/source authority evidence, require fresh applicable owner authorization

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cross-owner scope context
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

**Proposed; NotRun.** Valid actor with wrong Book grant receives no evidence or effect
