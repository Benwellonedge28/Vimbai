<!-- Translation basis context; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for translation basis context.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

maintain native basket, calculate consolidated read only on approved dated rate with original legs

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Translation basis context
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 100 USD +100 EUR only gives220 USD projected at1.20
