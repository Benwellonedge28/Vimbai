<!-- Read approved received and remaining independent fields; planned design only, no implementation claimed. -->

# Ownership

This file owns read approved received and remaining independent fields for ClaimId, Scope and qualification cutoff.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No merge of requested and approved or event side effects

# Integration

~~~text
Scoped ClaimId, Scope and qualification cutoff
   ↓
Read approved received and remaining independent fields
   ↓
Authorized claim query review
~~~

# Scalability

Index scoped claim query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing claim query and history.

# Serialization

Versioned scope, ClaimId, Scope and qualification cutoff, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Requested100 approved80 settled30 distinguishable.
