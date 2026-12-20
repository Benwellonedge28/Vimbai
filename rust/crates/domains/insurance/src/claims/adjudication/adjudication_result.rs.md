<!-- Retain exact adjudicated and settlement distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact adjudicated and settlement distinction for DecisionRef, accepted amount and receipt coverage.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not mark paid from result publication

# Integration

~~~text
Scoped DecisionRef, accepted amount and receipt coverage
   ↓
Retain exact adjudicated and settlement distinction
   ↓
Authorized adjudication result review
~~~

# Scalability

Use indexed scoped adjudication result reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior adjudication result and history.

# Serialization

Versioned scope, DecisionRef, accepted amount and receipt coverage, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD80 approved and USD30 verified leaves USD50 outstanding.
