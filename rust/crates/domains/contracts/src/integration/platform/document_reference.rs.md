<!-- Attachment access boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for attachment access boundary.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

do not infer permission from contract read access; redact unauthorized references and counts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Attachment access boundary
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

**Proposed; NotRun.** Viewer denied privileged attachment sees no metadata/counts
