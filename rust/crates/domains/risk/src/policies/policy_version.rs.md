<!-- Pin decision policy and fresh disclosure scope independently; planned design only, no implementation claimed. -->

# Ownership

This file owns pin decision policy and fresh disclosure scope independently for PolicyVersion, original report approval and present grant.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Historical approval no current release authority

# Integration

~~~text
Scoped PolicyVersion, original report approval and present grant
   ↓
Pin decision policy and fresh disclosure scope independently
   ↓
Authorized policy version review
~~~

# Scalability

Index scoped policy version at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy version and history.

# Serialization

Versioned scope, PolicyVersion, original report approval and present grant, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revoked recipient receives neither contents nor title.
