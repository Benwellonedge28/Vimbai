<!-- Return exact scoped measurement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns return exact scoped measurement evidence for ResultId, units and computation basis.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Results cannot infer financial effects or implicit FX

# Integration

~~~text
Scoped ResultId, units and computation basis
   ↓
Return exact scoped measurement evidence
   ↓
Authorized quantitative result review
~~~

# Scalability

Index scoped quantitative result at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original quantitative result state unchanged.

# Serialization

Versioned scope, ResultId, units and computation basis, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Separate denominated outputs remain in report.
