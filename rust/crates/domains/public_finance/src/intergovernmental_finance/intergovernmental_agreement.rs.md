<!-- Parties and retained scope proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for parties and retained scope proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

exact approved parties and operative edition scope required; equal totals don't rectify mapping mismatch

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Parties and retained scope proof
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

**Proposed; NotRun.** Two equal snapshots with wrong loan party do not reconcile
