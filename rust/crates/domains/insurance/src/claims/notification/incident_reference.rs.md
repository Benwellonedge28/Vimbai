<!-- Maintain separate evidence links; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain separate evidence links for OccurrenceId and named observation revisions.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Persist conflicting observations until designated resolution

# Integration

~~~text
Scoped OccurrenceId and named observation revisions
   ↓
Maintain separate evidence links
   ↓
Authorized incident reference review
~~~

# Scalability

Use indexed scoped incident reference reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior incident reference and history.

# Serialization

Versioned scope, OccurrenceId and named observation revisions, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Opposite-side trigger reports remain both visible.
