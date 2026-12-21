<!-- Deduplicate notices by scoped source identity; planned design only, no implementation claimed. -->

# Ownership

This file owns deduplicate notices by scoped source identity for NoticeOpId and normalized digest.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Same request returns prior notice; altered claimant conflicts

# Integration

~~~text
Scoped NoticeOpId and normalized digest
   ↓
Deduplicate notices by scoped source identity
   ↓
Authorized duplicate notification review
~~~

# Scalability

Use indexed scoped duplicate notification reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior duplicate notification and history.

# Serialization

Versioned scope, NoticeOpId and normalized digest, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Identical replay after lost reply records once.
