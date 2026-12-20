<!-- Read explicit coverage qualification status; planned design only, no implementation claimed. -->

# Ownership

This file owns read explicit coverage qualification status for PolicyCut, bound basis and exact limit state.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No fallback zero for missing amount

# Integration

~~~text
Scoped PolicyCut, bound basis and exact limit state
   ↓
Read explicit coverage qualification status
   ↓
Authorized coverage query review
~~~

# Scalability

Index scoped coverage query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing coverage query and history.

# Serialization

Versioned scope, PolicyCut, bound basis and exact limit state, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Unknown limit blocked, explicit zero displayed.
