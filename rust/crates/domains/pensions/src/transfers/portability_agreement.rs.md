<!-- Bind portability evidence to exact scope; planned design only, no implementation claimed. -->

# Ownership

This file owns bind portability evidence to exact scope for AgreementRef, SourceScheme and DestinationScheme.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Agreement not actual transfer settlement

# Integration

~~~text
Scoped AgreementRef, SourceScheme and DestinationScheme
   ↓
Bind portability evidence to exact scope
   ↓
Authorized portability agreement review
~~~

# Scalability

Index scoped portability agreement at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing portability agreement and history.

# Serialization

Versioned scope, AgreementRef, SourceScheme and DestinationScheme, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Both schemes agree terms while acknowledgment remains pending.
