<!-- Qualify owner decision separately from review; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify owner decision separately from review for TreatmentScope, DecisionEvidence and policy edition.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Assignment not literal action execution

# Integration

~~~text
Scoped TreatmentScope, DecisionEvidence and policy edition
   ↓
Qualify owner decision separately from review
   ↓
Authorized treatment policy review
~~~

# Scalability

Index scoped treatment policy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing treatment policy and history.

# Serialization

Versioned scope, TreatmentScope, DecisionEvidence and policy edition, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Reviewed status cannot replace authorized evidence.
