<!-- Assumption DAG applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assumption dag applicability.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

one immutable assumption set; reject cycles before evaluating scenario nodes

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assumption DAG applicability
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

**Proposed; NotRun.** Cycle yields no node outputs and baseline point independently visible
