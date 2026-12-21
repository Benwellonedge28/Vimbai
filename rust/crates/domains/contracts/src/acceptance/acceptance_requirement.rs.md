<!-- Acceptance coverage and eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for acceptance coverage and eligibility.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

must prove owner scope and valid units before mark accepted; quarantine counts outside qualified total

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Acceptance coverage and eligibility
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

**Proposed; NotRun.** One quarantined item never adds to seven accepted
