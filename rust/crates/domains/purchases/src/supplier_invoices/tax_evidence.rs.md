<!-- Exact tax basis and owner qualifier; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact tax basis and owner qualifier.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope-valid invoice isn't tax authority; missing tax decision stays unknown

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact tax basis and owner qualifier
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

**Proposed; NotRun.** Correct invoice with unqualified tax evidence remains unresolved
