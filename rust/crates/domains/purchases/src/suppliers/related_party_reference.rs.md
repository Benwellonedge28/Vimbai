<!-- Related party scope evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for related party scope evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

related label cannot create qualified supplier identity or cross-Book approval inheritance

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Related party scope evidence
   ↓
Authorized Purchases readers and qualification gate
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin exact source identity, scope, effective cut and policy revision.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped references, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Market Supply same name in two Books remains distinct
