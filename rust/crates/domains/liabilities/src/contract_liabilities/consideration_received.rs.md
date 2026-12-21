<!-- Separate observed consideration from discharge; planned design only, no implementation claimed. -->

# Ownership

This file owns separate observed consideration from discharge for ReceiptScope and matched component allocation.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Observation doesn't erase balance or post

# Integration

~~~text
Scoped ReceiptScope and matched component allocation
   ↓
Separate observed consideration from discharge
   ↓
Authorized consideration received review
~~~

# Scalability

Use scoped consideration received indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous consideration received status.

# Serialization

Versioned scope, ReceiptScope and matched component allocation, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD240 observed stays unapplied before authorized decision.
