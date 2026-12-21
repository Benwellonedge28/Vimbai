<!-- Distinguish estimate amount from assessed outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish estimate amount from assessed outcome for EstimateMoney, ScopedBasis and evidence status.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Probability qualification reported separately

# Integration

~~~text
Scoped EstimateMoney, ScopedBasis and evidence status
   ↓
Distinguish estimate amount from assessed outcome
   ↓
Authorized best estimate review
~~~

# Scalability

Use scoped best estimate indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous best estimate status.

# Serialization

Versioned scope, EstimateMoney, ScopedBasis and evidence status, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD80 estimate not automatic recognized balance.
