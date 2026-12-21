<!-- Check current claimant scope for notice; planned design only, no implementation claimed. -->

# Ownership

This file owns check current claimant scope for notice for ClaimantId, PolicyRef and authority edition.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

No lookups leaking foreign Book policy details

# Integration

~~~text
Scoped ClaimantId, PolicyRef and authority edition
   ↓
Check current claimant scope for notice
   ↓
Authorized notification validation review
~~~

# Scalability

Use indexed scoped notification validation reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior notification validation and history.

# Serialization

Versioned scope, ClaimantId, PolicyRef and authority edition, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Foreign policy ref gives scoped refusal without new record.
