<!-- Partial agreement transcript scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for partial agreement transcript scope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

evidence identifies exact accepted term edition and leaves disputed term visible under own scope

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Partial agreement transcript scope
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

**Proposed; NotRun.** One accepted term and one disputed do not produce whole contract assent
