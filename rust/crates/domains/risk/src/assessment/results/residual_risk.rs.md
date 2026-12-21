<!-- Distinguish residual candidate from approved action; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish residual candidate from approved action for AssessmentRef, known control evidence and review scope.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

A reviewed signal cannot prove control execution

# Integration

~~~text
Scoped AssessmentRef, known control evidence and review scope
   ↓
Distinguish residual candidate from approved action
   ↓
Authorized residual risk review
~~~

# Scalability

Use indexed scoped residual risk reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior residual risk and history.

# Serialization

Versioned scope, AssessmentRef, known control evidence and review scope, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** No owner evidence means unresolved candidate.
