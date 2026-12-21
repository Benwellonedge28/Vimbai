<!-- Distinguish estimate and confirmed bonus decision; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish estimate and confirmed bonus decision for BonusEstimateRef and approved recognition proof.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Heuristics cannot authorize payroll or posting

# Integration

~~~text
Scoped BonusEstimateRef and approved recognition proof
   ↓
Distinguish estimate and confirmed bonus decision
   ↓
Authorized bonus obligation review
~~~

# Scalability

Use scoped bonus obligation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous bonus obligation status.

# Serialization

Versioned scope, BonusEstimateRef and approved recognition proof, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing evidence leaves candidate unqualified.
