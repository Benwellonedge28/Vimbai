<!-- Liquidity scope and restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for liquidity scope and restriction.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compute available only in matching qualified currency and scope; other components separate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Liquidity scope and restriction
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

**Proposed; NotRun.** USD100 available+EUR100 restricted never USD/EUR200 available
