<!-- Enforce current recipient rights on publication; planned design only, no implementation claimed. -->

# Ownership

This file owns enforce current recipient rights on publication for ReportRef, original approval and current scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Approval retained not executable after revocation

# Integration

~~~text
Scoped ReportRef, original approval and current scope
   ↓
Enforce current recipient rights on publication
   ↓
Authorized executive risk report review
~~~

# Scalability

Index scoped executive risk report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing executive risk report and history.

# Serialization

Versioned scope, ReportRef, original approval and current scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revoked user receives neither remaining report nor title.
