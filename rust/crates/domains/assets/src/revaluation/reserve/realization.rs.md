<!-- Distinguish realized outcome from proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish realized outcome from proposal for ReserveEffectRef, authorized Accounting source and receipt.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No automatic realization at retirement

# Integration

~~~text
Scoped ReserveEffectRef, authorized Accounting source and receipt
   ↓
Distinguish realized outcome from proposal
   ↓
Authorized realization review
~~~

# Scalability

Use scoped realization indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous realization status.

# Serialization

Versioned scope, ReserveEffectRef, authorized Accounting source and receipt, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD300 quote does not prove realization.
