<!-- Register complaint without changing policy; planned design only, no implementation claimed. -->

# Ownership

This file owns register complaint without changing policy for Scoped complaint ID and eligible claimant authority.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not infer allegations as verified

# Integration

~~~text
Scoped Scoped complaint ID and eligible claimant authority
   ↓
Register complaint without changing policy
   ↓
Authorized complaint review
~~~

# Scalability

Index scoped complaint at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing complaint and history.

# Serialization

Versioned scope, Scoped complaint ID and eligible claimant authority, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Foreign Book role cannot create local complaint record.
