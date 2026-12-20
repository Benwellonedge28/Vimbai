<!-- Distinguish qualified actual zero from missing actual; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish qualified actual zero from missing actual for AssetBasisCut, actual result and expected return.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No expected return added to actual

# Integration

~~~text
Scoped AssetBasisCut, actual result and expected return
   ↓
Distinguish qualified actual zero from missing actual
   ↓
Authorized asset reconciliation review
~~~

# Scalability

Index scoped asset reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing asset reconciliation and history.

# Serialization

Versioned scope, AssetBasisCut, actual result and expected return, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 1000 opening, actual0 expected25 yields1000 actual basis.
