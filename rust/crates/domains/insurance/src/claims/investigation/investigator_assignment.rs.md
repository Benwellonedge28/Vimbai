<!-- Separate reviewer assignment from resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns separate reviewer assignment from resolution for ReviewerGrant, CaseId and assignment revision.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Assignment cannot authorize threshold decision or payment

# Integration

~~~text
Scoped ReviewerGrant, CaseId and assignment revision
   ↓
Separate reviewer assignment from resolution
   ↓
Authorized investigator assignment review
~~~

# Scalability

Use indexed scoped investigator assignment reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior investigator assignment and history.

# Serialization

Versioned scope, ReviewerGrant, CaseId and assignment revision, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Two disputed reports remain unresolved after reviewer assigned.
