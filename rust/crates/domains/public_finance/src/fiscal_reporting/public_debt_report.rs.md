<!-- Debt-report party provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for debt-report party provenance.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

source party IDs, fiscal cut and scope must qualify before elimination; same amounts insufficient

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Debt-report party provenance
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

**Proposed; NotRun.** Equal totals matched to wrong borrower fail
