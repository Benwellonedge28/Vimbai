<!-- Cancel only eligible scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cancel only eligible scope.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

do not cancel qualified accepted history; unresolved held and unreceived need explicit decision

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cancel only eligible scope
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

**Proposed; NotRun.** 12 ordered, 9 accepted; any request to cancel the final 3 must name eligible units
