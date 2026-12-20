<!-- Retain historical estimate reviews; planned design only, no implementation claimed. -->

# Ownership

This file owns retain historical estimate reviews for ClaimsCut, prior allowance estimate and assumption versions.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not re-label as actual settlement or Ledger event

# Integration

~~~text
Scoped ClaimsCut, prior allowance estimate and assumption versions
   ↓
Retain historical estimate reviews
   ↓
Authorized claims development report review
~~~

# Scalability

Index scoped claims development report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing claims development report and history.

# Serialization

Versioned scope, ClaimsCut, prior allowance estimate and assumption versions, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 75 prior estimate preserved after qualified revision.
