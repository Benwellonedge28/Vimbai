<!-- Track qualification exceptions by programme revision; planned design only, no implementation claimed. -->

# Ownership

This file owns track qualification exceptions by programme revision for ExceptionRef, scope and authorization evidence.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not merge overlapping programme terms by fallback

# Integration

~~~text
Scoped ExceptionRef, scope and authorization evidence
   ↓
Track qualification exceptions by programme revision
   ↓
Authorized exceptions review
~~~

# Scalability

Index scoped exceptions at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing exceptions and history.

# Serialization

Versioned scope, ExceptionRef, scope and authorization evidence, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two source intervals stay independently unresolved absent coordination.
