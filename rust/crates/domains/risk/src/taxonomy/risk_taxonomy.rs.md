<!-- Scope taxonomy to owning Book tests; planned design only, no implementation claimed. -->

# Ownership

This file owns scope taxonomy to owning book tests for TaxonomyRev, CategoryKey and BookId.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Category policy aliases do not cross scopes

# Integration

~~~text
Scoped TaxonomyRev, CategoryKey and BookId
   ↓
Scope taxonomy to owning Book tests
   ↓
Authorized risk taxonomy review
~~~

# Scalability

Index scoped risk taxonomy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk taxonomy and history.

# Serialization

Versioned scope, TaxonomyRev, CategoryKey and BookId, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Different Books keep different approved limits.
