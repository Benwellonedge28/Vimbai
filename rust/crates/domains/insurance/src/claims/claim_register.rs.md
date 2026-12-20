<!-- Claim register readback; planned design only, no implementation claimed. -->

# Ownership

This file owns claim register readback for ClaimCut and beneficiary keys.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Reconcile claims by scoped keys, not counts

# Integration

~~~text
Scoped ClaimCut and beneficiary keys
   ↓
Claim register readback
   ↓
Authorized claim register review
~~~

# Scalability

Use indexed scoped claim register reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior claim register and history.

# Serialization

Versioned scope, ClaimCut and beneficiary keys, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed beneficiary link blocks cutover.
