<!-- Scope comparison request to stable member mappings; planned design only, no implementation claimed. -->

# Ownership

This file owns scope comparison request to stable member mappings for RequestOpId, SchemeCut and explicit source scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Request does not perform transfer or mutate history

# Integration

~~~text
Scoped RequestOpId, SchemeCut and explicit source scope
   ↓
Scope comparison request to stable member mappings
   ↓
Authorized reconciliation request review
~~~

# Scalability

Index scoped reconciliation request at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reconciliation request and history.

# Serialization

Versioned scope, RequestOpId, SchemeCut and explicit source scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Equal totals with swapping still returned as discrepancy.
