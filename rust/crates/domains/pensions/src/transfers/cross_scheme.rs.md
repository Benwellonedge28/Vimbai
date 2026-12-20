<!-- Require independent confirmations across exact schemes; planned design only, no implementation claimed. -->

# Ownership

This file owns require independent confirmations across exact schemes for SourceSchemeRef, TargetSchemeRef and receipt status.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Source approval alone can't certify accepted or settled

# Integration

~~~text
Scoped SourceSchemeRef, TargetSchemeRef and receipt status
   ↓
Require independent confirmations across exact schemes
   ↓
Authorized cross scheme review
~~~

# Scalability

Index scoped cross scheme at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing cross scheme and history.

# Serialization

Versioned scope, SourceSchemeRef, TargetSchemeRef and receipt status, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Target request acknowledgment remains provisional.
