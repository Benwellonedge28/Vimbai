<!-- Keep proposed credited intervals distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns keep proposed credited intervals distinct for OriginalServiceHistory and candidate coordination refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not count overlapping intervals twice

# Integration

~~~text
Scoped OriginalServiceHistory and candidate coordination refs
   ↓
Keep proposed credited intervals distinct
   ↓
Authorized service credit transfer review
~~~

# Scalability

Index scoped service credit transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing service credit transfer and history.

# Serialization

Versioned scope, OriginalServiceHistory and candidate coordination refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Six months from two programmes remain separate.
