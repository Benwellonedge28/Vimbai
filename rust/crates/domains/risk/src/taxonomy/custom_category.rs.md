<!-- Qualify scoped custom labels independently; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify scoped custom labels independently for CategoryId, Book and taxonomy version.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No foreign threshold from same custom label

# Integration

~~~text
Scoped CategoryId, Book and taxonomy version
   ↓
Qualify scoped custom labels independently
   ↓
Authorized custom category review
~~~

# Scalability

Index scoped custom category at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing custom category and history.

# Serialization

Versioned scope, CategoryId, Book and taxonomy version, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two Books' approvals remain distinct.
