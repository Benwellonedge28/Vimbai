<!-- Keep measured usage separate from asset status; planned design only, no implementation claimed. -->

# Ownership

This file owns keep measured usage separate from asset status for UsageProof and published schedule basis.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Do not infer physical control from usage record

# Integration

~~~text
Scoped UsageProof and published schedule basis
   ↓
Keep measured usage separate from asset status
   ↓
Authorized usage based review
~~~

# Scalability

Use scoped usage based indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous usage based status.

# Serialization

Versioned scope, UsageProof and published schedule basis, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD100 proposed value leaves status active.
