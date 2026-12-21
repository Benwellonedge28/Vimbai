<!-- Present treatment verification separately; planned design only, no implementation claimed. -->

# Ownership

This file owns present treatment verification separately for TreatmentId, review status and owner proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Read-only request cannot apply penalties

# Integration

~~~text
Scoped TreatmentId, review status and owner proof
   ↓
Present treatment verification separately
   ↓
Authorized treatment query review
~~~

# Scalability

Index scoped treatment query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing treatment query and history.

# Serialization

Versioned scope, TreatmentId, review status and owner proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Reviewed with missing outcome remains unresolved.
