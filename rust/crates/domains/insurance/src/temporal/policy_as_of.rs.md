<!-- Preserve policy and quote status on historical query; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve policy and quote status on historical query for PolicyId, effective and recorded cutoffs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Current update not substituted for prior view

# Integration

~~~text
Scoped PolicyId, effective and recorded cutoffs
   ↓
Preserve policy and quote status on historical query
   ↓
Authorized policy as of review
~~~

# Scalability

Index scoped policy as of at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy as of and history.

# Serialization

Versioned scope, PolicyId, effective and recorded cutoffs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Repriced offer leaves earlier100 readable.
