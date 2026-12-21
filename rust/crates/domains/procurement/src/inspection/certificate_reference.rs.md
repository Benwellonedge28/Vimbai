<!-- Inspection certificate scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for inspection certificate scope.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind certificate to exact receipt, unit and original order edition; certificate transport does not itself accept

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Inspection certificate scope
   ↓
Authorized Procurement readers and qualification gate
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

**Proposed; NotRun.** One of10 remains held; only verified nine supports22.50
