<!-- Appropriation status prior cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for appropriation status prior cuts.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

show approved/committed/spent at applicable cut; never rewrite historic owner amounts due to later release

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Appropriation status prior cuts
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 100 approval +70 hold +30 application gives kept 40/30/30 current and earlier hold70
