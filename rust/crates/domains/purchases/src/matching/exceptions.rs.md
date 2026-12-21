<!-- Tax and acceptance exception separation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for tax and acceptance exception separation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

explicit unresolved tax basis and partial quality evidence neither zero nor complete

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Tax and acceptance exception separation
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

**Proposed; NotRun.** Missing tax and partial inspection no qualified posted invoice
