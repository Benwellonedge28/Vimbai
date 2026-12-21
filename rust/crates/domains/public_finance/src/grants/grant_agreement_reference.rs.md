<!-- Restricted grant agreement link; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for restricted grant agreement link.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind exact grant and operative programme terms independently from disbursement evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Restricted grant agreement link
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

**Proposed; NotRun.** 100 restricted,60/30 assigned,10 unassigned
