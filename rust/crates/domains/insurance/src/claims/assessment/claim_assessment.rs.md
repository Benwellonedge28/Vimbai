<!-- Preserve assessed versus approved amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve assessed versus approved amounts for AssessmentRef and qualified decision/receipt status.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Assessment not approval, receipt or payment

# Integration

~~~text
Scoped AssessmentRef and qualified decision/receipt status
   ↓
Preserve assessed versus approved amounts
   ↓
Authorized claim assessment review
~~~

# Scalability

Index scoped claim assessment at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original claim assessment state unchanged.

# Serialization

Versioned scope, AssessmentRef and qualified decision/receipt status, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 assessed and USD80 approved remain separate.
