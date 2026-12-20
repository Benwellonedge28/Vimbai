<!-- Profile still requires grant; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for profile still requires grant.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

validate Book/profile association and exact caller capability independently, never trigger posting on profile change

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Profile still requires grant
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

**Proposed; NotRun.** Hustle→Sole Trader preserves history, Company cannot inherit grants or liabilities
