<!-- Single authorised release admission; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for single authorised release admission.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

conditionally reserve exact remaining approved units once by original operation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Single authorised release admission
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

**Proposed; NotRun.** Two8-unit releases vs12 ceiling produce one admitted
