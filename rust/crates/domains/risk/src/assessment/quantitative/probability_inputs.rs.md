<!-- Represent candidate probability inputs as uncertain; planned design only, no implementation claimed. -->

# Ownership

This file owns represent candidate probability inputs as uncertain for InputBasis, model revision and missingness.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No guessed probability when evidence absences

# Integration

~~~text
Scoped InputBasis, model revision and missingness
   ↓
Represent candidate probability inputs as uncertain
   ↓
Authorized probability inputs review
~~~

# Scalability

Index scoped probability inputs at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original probability inputs state unchanged.

# Serialization

Versioned scope, InputBasis, model revision and missingness, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Survey incomplete remains unknown.
