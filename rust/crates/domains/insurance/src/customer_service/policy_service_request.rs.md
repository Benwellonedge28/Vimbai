<!-- Verify requester scope before staging inquiry; planned design only, no implementation claimed. -->

# Ownership

This file owns verify requester scope before staging inquiry for RequestId, PolicyRef and GrantRevision.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Service request cannot modify insurance status

# Integration

~~~text
Scoped RequestId, PolicyRef and GrantRevision
   ↓
Verify requester scope before staging inquiry
   ↓
Authorized policy service request review
~~~

# Scalability

Index scoped policy service request at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy service request and history.

# Serialization

Versioned scope, RequestId, PolicyRef and GrantRevision, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Cross-Book applicant rejected before policy details exposed.
