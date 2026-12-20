<!-- Read scoped deposit coverage without changing balances; planned design only, no implementation claimed. -->

# Ownership

This file owns read scoped deposit coverage without changing balances for DepositEvidenceRef and independent assignment status.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Cash received differs from released liability

# Integration

~~~text
Scoped DepositEvidenceRef and independent assignment status
   ↓
Read scoped deposit coverage without changing balances
   ↓
Authorized customer deposits review
~~~

# Scalability

Use scoped customer deposits indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous customer deposits status.

# Serialization

Versioned scope, DepositEvidenceRef and independent assignment status, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Partial amount remains against exact recipient only.
