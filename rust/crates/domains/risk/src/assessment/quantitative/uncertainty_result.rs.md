<!-- Separate outcome uncertainty and evidence gaps; planned design only, no implementation claimed. -->

# Ownership

This file owns separate outcome uncertainty and evidence gaps for AssessmentId, uncertainty model and missing inputs.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Partial observation cannot certify compliance

# Integration

~~~text
Scoped AssessmentId, uncertainty model and missing inputs
   ↓
Separate outcome uncertainty and evidence gaps
   ↓
Authorized uncertainty result review
~~~

# Scalability

Index scoped uncertainty result at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original uncertainty result state unchanged.

# Serialization

Versioned scope, AssessmentId, uncertainty model and missing inputs, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Missing survey fact preserves incomplete status.
