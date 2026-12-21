<!-- Compare member mapping even with same balances; planned design only, no implementation claimed. -->

# Ownership

This file owns compare member mapping even with same balances for SourceMemberKey, target scope and balance proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No auto merge from same amounts

# Integration

~~~text
Scoped SourceMemberKey, target scope and balance proof
   ↓
Compare member mapping even with same balances
   ↓
Authorized member reconciliation review
~~~

# Scalability

Index scoped member reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing member reconciliation and history.

# Serialization

Versioned scope, SourceMemberKey, target scope and balance proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed identifiers fail replay after import.
