<!-- Exact quotation term binding; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact quotation term binding.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain original native price and quantity terms frozen with approval revision

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact quotation term binding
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

**Proposed; NotRun.** R2 revised price needs new approval
