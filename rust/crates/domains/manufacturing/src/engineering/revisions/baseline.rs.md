<!-- Freeze order planning evidence basis; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze order planning evidence basis for WorkOrderId, BOMRevision and qualified product refs.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

No rebase of started or historical work without authorized correction

# Integration

~~~text
Scoped WorkOrderId, BOMRevision and qualified product refs
   ↓
Freeze order planning evidence basis
   ↓
Authorized baseline view
~~~

# Scalability

Index by scoped baseline key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for baseline.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, WorkOrderId, BOMRevision and qualified product refs, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V1 work remains tied to original A after V2 approved.
