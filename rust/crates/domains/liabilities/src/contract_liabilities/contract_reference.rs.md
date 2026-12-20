<!-- Bind accepted service exactly to scoped terms; planned design only, no implementation claimed. -->

# Ownership

This file owns bind accepted service exactly to scoped terms for OriginalContractId, supplier and service fact revision.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Same amount does not establish same obligation

# Integration

~~~text
Scoped OriginalContractId, supplier and service fact revision
   ↓
Bind accepted service exactly to scoped terms
   ↓
Authorized contract reference review
~~~

# Scalability

Use scoped contract reference indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous contract reference status.

# Serialization

Versioned scope, OriginalContractId, supplier and service fact revision, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Wrong supplier excluded when invoice80 arrives.
