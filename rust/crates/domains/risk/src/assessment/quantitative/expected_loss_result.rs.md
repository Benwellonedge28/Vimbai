<!-- Keep derived loss projection denominated; planned design only, no implementation claimed. -->

# Ownership

This file owns keep derived loss projection denominated for ModelCut and exact exposure units.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Expected loss not posting or exchange

# Integration

~~~text
Scoped ModelCut and exact exposure units
   ↓
Keep derived loss projection denominated
   ↓
Authorized expected loss result review
~~~

# Scalability

Index scoped expected loss result at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original expected loss result state unchanged.

# Serialization

Versioned scope, ModelCut and exact exposure units, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD and EUR projections remain independent.
