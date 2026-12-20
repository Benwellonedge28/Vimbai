<!-- Retrieve exact scope limit and approved edition; planned design only, no implementation claimed. -->

# Ownership

This file owns retrieve exact scope limit and approved edition for RiskLimitId, Book and policy cutoff.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No fallback to another Book

# Integration

~~~text
Scoped RiskLimitId, Book and policy cutoff
   ↓
Retrieve exact scope limit and approved edition
   ↓
Authorized risk limit review
~~~

# Scalability

Index scoped risk limit at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk limit and history.

# Serialization

Versioned scope, RiskLimitId, Book and policy cutoff, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Identical exposure can evaluate under distinct limits.
