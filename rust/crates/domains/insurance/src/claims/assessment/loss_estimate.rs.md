<!-- Keep loss estimate editions independent; planned design only, no implementation claimed. -->

# Ownership

This file owns keep loss estimate editions independent for EstimateId, assumption cut and exact candidate value.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Changed assumption creates a new reviewed edition, not receipt

# Integration

~~~text
Scoped EstimateId, assumption cut and exact candidate value
   ↓
Keep loss estimate editions independent
   ↓
Authorized loss estimate review
~~~

# Scalability

Use indexed scoped loss estimate reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior loss estimate and history.

# Serialization

Versioned scope, EstimateId, assumption cut and exact candidate value, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD75 prior estimate stays visible after update.
