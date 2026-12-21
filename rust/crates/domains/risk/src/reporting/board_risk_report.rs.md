<!-- Require scope-based board report access; planned design only, no implementation claimed. -->

# Ownership

This file owns require scope-based board report access for BoardAudience, ReportCut and current grant.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Board role alone cannot override later revocation

# Integration

~~~text
Scoped BoardAudience, ReportCut and current grant
   ↓
Require scope-based board report access
   ↓
Authorized board risk report review
~~~

# Scalability

Use indexed scoped board risk report reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior board risk report and history.

# Serialization

Versioned scope, BoardAudience, ReportCut and current grant, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Revoked viewer sees neither report metadata nor contents.
