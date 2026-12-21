<!-- Check claimant relationship within policy scope; planned design only, no implementation claimed. -->

# Ownership

This file owns check claimant relationship within policy scope for ClaimantRef and exact insurer/policy scope.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not qualify person from other Book proof

# Integration

~~~text
Scoped ClaimantRef and exact insurer/policy scope
   ↓
Check claimant relationship within policy scope
   ↓
Authorized claimant validation review
~~~

# Scalability

Use indexed scoped claimant validation reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior claimant validation and history.

# Serialization

Versioned scope, ClaimantRef and exact insurer/policy scope, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Foreign Book role leaves all local claim states unchanged.
