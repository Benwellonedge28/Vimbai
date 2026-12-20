<!-- Check approval current at release; planned design only, no implementation claimed. -->

# Ownership

This file owns check approval current at release for ReleaseIntentId, expected plan scope and applicable grant.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Do not use historical approval for changed scope or revoked authority

# Integration

~~~text
Scoped ReleaseIntentId, expected plan scope and applicable grant
   ↓
Check approval current at release
   ↓
Authorized approval view
~~~

# Scalability

Index by scoped approval key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for approval.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ReleaseIntentId, expected plan scope and applicable grant, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V1 approval cannot release V2.
