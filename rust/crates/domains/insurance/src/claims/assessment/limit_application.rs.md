<!-- Do not conflate explicit zero and unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns do not conflate explicit zero and unknown for BoundPolicyRef, scope and typed LimitState.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Zero produces zero limit, unknown blocks determination

# Integration

~~~text
Scoped BoundPolicyRef, scope and typed LimitState
   ↓
Do not conflate explicit zero and unknown
   ↓
Authorized limit application review
~~~

# Scalability

Use indexed scoped limit application reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior limit application and history.

# Serialization

Versioned scope, BoundPolicyRef, scope and typed LimitState, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Zero makes zero coverage candidate, no implicit substitute.
