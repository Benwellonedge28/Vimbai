<!-- Show approved observed and open benefit; planned design only, no implementation claimed. -->

# Ownership

This file owns show approved observed and open benefit for MemberCut, approval and independently observed amounts.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Posting does not satisfy cash confirmation

# Integration

~~~text
Scoped MemberCut, approval and independently observed amounts
   ↓
Show approved observed and open benefit
   ↓
Authorized benefit statement review
~~~

# Scalability

Use indexed scoped benefit statement reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior benefit statement and history.

# Serialization

Versioned scope, MemberCut, approval and independently observed amounts, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD60 approved, USD40 observed leaves USD20.
