<!-- Fence approved administrative release; planned design only, no implementation claimed. -->

# Ownership

This file owns fence approved administrative release for ReleasePolicyRevision and disposition receipt.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Rework review does not substitute qualified release

# Integration

~~~text
Scoped ReleasePolicyRevision and disposition receipt
   ↓
Fence approved administrative release
   ↓
Authorized release policy view
~~~

# Scalability

Index by scoped release policy key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for release policy.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ReleasePolicyRevision and disposition receipt, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two held units stay held after reviewed administrative rework.
