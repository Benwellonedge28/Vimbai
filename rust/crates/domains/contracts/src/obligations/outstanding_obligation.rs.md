<!-- Exact accepted remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact accepted remainder.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

subtract independently accepted fulfillment only; held and rejected not applied

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact accepted remainder
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** 10 authorized with7 accepted leaves3, not1
