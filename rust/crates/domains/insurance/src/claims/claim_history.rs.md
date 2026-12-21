<!-- Freeze decision history and replay outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze decision history and replay outcome for ClaimId, decision receipt and recorded cut.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Retain historical decisions and recover original operation once

# Integration

~~~text
Scoped ClaimId, decision receipt and recorded cut
   ↓
Freeze decision history and replay outcome
   ↓
Authorized claim history review
~~~

# Scalability

Use indexed scoped claim history reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior claim history and history.

# Serialization

Versioned scope, ClaimId, decision receipt and recorded cut, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Lost reply creates no second decision.
