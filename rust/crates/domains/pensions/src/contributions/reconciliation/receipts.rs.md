<!-- Compare verified receipts to exact deductions; planned design only, no implementation claimed. -->

# Ownership

This file owns compare verified receipts to exact deductions for DeductionCut and fund receipt refs.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Matching amount and timing alone cannot prove linkage

# Integration

~~~text
Scoped DeductionCut and fund receipt refs
   ↓
Compare verified receipts to exact deductions
   ↓
Authorized receipts review
~~~

# Scalability

Use indexed scoped receipts reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior receipts and history.

# Serialization

Versioned scope, DeductionCut and fund receipt refs, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD80 proven once leaves USD20 open.
