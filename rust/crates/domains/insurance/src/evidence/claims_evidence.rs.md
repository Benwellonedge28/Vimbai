<!-- Tag adjudication and payment owners independently; planned design only, no implementation claimed. -->

# Ownership

This file owns tag adjudication and payment owners independently for ClaimRef, evidence kind and qualified owner.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Approval evidence cannot stand in for authorized receipt

# Integration

~~~text
Scoped ClaimRef, evidence kind and qualified owner
   ↓
Tag adjudication and payment owners independently
   ↓
Authorized claims evidence review
~~~

# Scalability

Index scoped claims evidence at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing claims evidence and history.

# Serialization

Versioned scope, ClaimRef, evidence kind and qualified owner, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 80 approval with no receipt leaves zero observed.
