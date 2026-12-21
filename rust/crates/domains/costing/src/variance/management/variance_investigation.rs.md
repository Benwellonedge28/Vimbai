<!-- Evidence-complete investigation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for evidence-complete investigation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

surface unresolved conflict when equal amounts point to distinct jobs; validated candidate isn't durable effect

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Evidence-complete investigation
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

**Proposed; NotRun.** Wrong-job equal value stays open; missing posting evidence means unposted
