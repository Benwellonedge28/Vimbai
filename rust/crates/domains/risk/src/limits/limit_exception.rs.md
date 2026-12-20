<!-- Validate exact scoped exception evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact scoped exception evidence for ExceptionId, limit version and Book.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Approval cannot cover another Book or threshold

# Integration

~~~text
Scoped ExceptionId, limit version and Book
   ↓
Validate exact scoped exception evidence
   ↓
Authorized limit exception review
~~~

# Scalability

Index scoped limit exception at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing limit exception and history.

# Serialization

Versioned scope, ExceptionId, limit version and Book, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Foreign limit exception separately refused.
