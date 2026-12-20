<!-- Separate claims value stages; planned design only, no implementation claimed. -->

# Ownership

This file owns separate claims value stages for ClaimId and submitted/approved/observed amounts.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Store independently qualified observations, never paid from approval

# Integration

~~~text
Scoped ClaimId and submitted/approved/observed amounts
   ↓
Separate claims value stages
   ↓
Authorized claim record review
~~~

# Scalability

Use indexed scoped claim record reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior claim record and history.

# Serialization

Versioned scope, ClaimId and submitted/approved/observed amounts, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD100 submitted, USD80 approved and USD30 confirmed remain distinct.
