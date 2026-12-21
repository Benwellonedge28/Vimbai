<!-- Invoice versus milestone evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for invoice versus milestone evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

external invoice reference must not expand accepted quantity or certify payment

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Invoice versus milestone evidence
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

**Proposed; NotRun.** Invoice bill claim with7 approved acceptances of10 caps match at7
