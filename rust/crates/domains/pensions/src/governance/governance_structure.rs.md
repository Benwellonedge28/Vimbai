<!-- Separate governance structure from person access; planned design only, no implementation claimed. -->

# Ownership

This file owns separate governance structure from person access for SchemeId, edition and current disclosure grant.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Committee role does not imply report disclosure

# Integration

~~~text
Scoped SchemeId, edition and current disclosure grant
   ↓
Separate governance structure from person access
   ↓
Authorized governance structure review
~~~

# Scalability

Use indexed scoped governance structure reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior governance structure and history.

# Serialization

Versioned scope, SchemeId, edition and current disclosure grant, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Revoked viewer denied despite prior release review.
