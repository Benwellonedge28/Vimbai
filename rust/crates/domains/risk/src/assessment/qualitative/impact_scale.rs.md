<!-- Scope impact levels to evidence definition; planned design only, no implementation claimed. -->

# Ownership

This file owns scope impact levels to evidence definition for ImpactPolicy, source cut and confidence state.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Unanswered item cannot be classified low impact

# Integration

~~~text
Scoped ImpactPolicy, source cut and confidence state
   ↓
Scope impact levels to evidence definition
   ↓
Authorized impact scale review
~~~

# Scalability

Index scoped impact scale at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original impact scale state unchanged.

# Serialization

Versioned scope, ImpactPolicy, source cut and confidence state, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Missing responses remain incomplete.
