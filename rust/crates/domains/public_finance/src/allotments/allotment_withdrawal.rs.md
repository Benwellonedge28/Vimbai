<!-- Withdrawal result receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for withdrawal result receipt.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record withheld/released outcomes independently via original operation ID; no balance mutation from request alone

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Withdrawal result receipt
   ↓
Authorized Public_Finance administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective time and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation, with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Retry changes neither 40 committed nor30 spent after confirmed30 application
