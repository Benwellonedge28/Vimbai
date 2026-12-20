<!-- Indicator identity and coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for indicator identity and coverage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

pin indicator reference, measured unit and reporting cut rather than displaying requested target as fact

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Indicator identity and coverage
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

**Proposed; NotRun.** 100 target and73 evidence only 73 actual observed
