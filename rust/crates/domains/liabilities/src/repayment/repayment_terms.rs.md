<!-- Freeze actual agreed repayment terms; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze actual agreed repayment terms for ContractCut, dated amounts and scope.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate terms cannot amend approved schedule

# Integration

~~~text
Scoped ContractCut, dated amounts and scope
   ↓
Freeze actual agreed repayment terms
   ↓
Authorized repayment terms review
~~~

# Scalability

Index scoped repayment terms at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior repayment terms and history.

# Serialization

Versioned scope, ContractCut, dated amounts and scope, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD150/250/600 remain exact.
