<!-- Show approved candidate and received coverage separately; planned design only, no implementation claimed. -->

# Ownership

This file owns show approved candidate and received coverage separately for AssessmentCut, exact amount and evidence status.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Numeric result does not qualify approval or receipt

# Integration

~~~text
Scoped AssessmentCut, exact amount and evidence status
   ↓
Show approved candidate and received coverage separately
   ↓
Authorized assessment result review
~~~

# Scalability

Index scoped assessment result at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original assessment result state unchanged.

# Serialization

Versioned scope, AssessmentCut, exact amount and evidence status, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD80 approved stays unresolved for payments until independently observed.
