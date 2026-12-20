<!-- Program assignment eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for program assignment eligibility.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

only independently qualified grant recipients/programmes may receive attribution; no recipient receipt inferred

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Program assignment eligibility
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

**Proposed; NotRun.** 60 and30 eligible from100; remain10 unassigned
