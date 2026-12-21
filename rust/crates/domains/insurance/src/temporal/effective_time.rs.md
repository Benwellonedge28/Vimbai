<!-- Select bound evidence by effective cut; planned design only, no implementation claimed. -->

# Ownership

This file owns select bound evidence by effective cut for PolicyScope, effective timestamp and authority.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Quote dates alone cannot prove coverage

# Integration

~~~text
Scoped PolicyScope, effective timestamp and authority
   ↓
Select bound evidence by effective cut
   ↓
Authorized effective time review
~~~

# Scalability

Index scoped effective time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing effective time and history.

# Serialization

Versioned scope, PolicyScope, effective timestamp and authority, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Repricing preserves prior quote and historical dates.
