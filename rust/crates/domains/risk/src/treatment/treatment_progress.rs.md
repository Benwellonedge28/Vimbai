<!-- Read historical milestones without triggering effect; planned design only, no implementation claimed. -->

# Ownership

This file owns read historical milestones without triggering effect for TreatmentId, scoped event cutoff and verified proof.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Updated progress label is not independent effect

# Integration

~~~text
Scoped TreatmentId, scoped event cutoff and verified proof
   ↓
Read historical milestones without triggering effect
   ↓
Authorized treatment progress review
~~~

# Scalability

Index scoped treatment progress at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original treatment progress state unchanged.

# Serialization

Versioned scope, TreatmentId, scoped event cutoff and verified proof, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Reviewed remains distinct from completed.
