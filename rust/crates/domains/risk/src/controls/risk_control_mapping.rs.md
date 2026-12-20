<!-- Match exact controlled risk relationships; planned design only, no implementation claimed. -->

# Ownership

This file owns match exact controlled risk relationships for RiskId, ControlRef and scoped approval.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Mapping qualification requires record-level comparison

# Integration

~~~text
Scoped RiskId, ControlRef and scoped approval
   ↓
Match exact controlled risk relationships
   ↓
Authorized risk control mapping review
~~~

# Scalability

Use indexed scoped risk control mapping reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior risk control mapping and history.

# Serialization

Versioned scope, RiskId, ControlRef and scoped approval, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Equal counts with swapped control associations block migration.
