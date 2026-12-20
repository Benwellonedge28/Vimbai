<!-- Record contribution observation unchanged; planned design only, no implementation claimed. -->

# Ownership

This file owns record contribution observation unchanged for ContributionId, source receipt and exact Money.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Deduction and bank/fund receipt evidence separately typed

# Integration

~~~text
Scoped ContributionId, source receipt and exact Money
   ↓
Record contribution observation unchanged
   ↓
Authorized contribution review
~~~

# Scalability

Use indexed scoped contribution reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior contribution and history.

# Serialization

Versioned scope, ContributionId, source receipt and exact Money, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD100 deducted and USD80 observed leave USD20.
