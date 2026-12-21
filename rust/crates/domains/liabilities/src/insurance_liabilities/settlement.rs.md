<!-- Reconcile scoped claim-payment observation only; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile scoped claim-payment observation only for ReceiptId, currency and original allocation digest.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No money execution or duplicate application

# Integration

~~~text
Scoped ReceiptId, currency and original allocation digest
   ↓
Reconcile scoped claim-payment observation only
   ↓
Authorized settlement review
~~~

# Scalability

Use scoped settlement indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous settlement status.

# Serialization

Versioned scope, ReceiptId, currency and original allocation digest, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Observed payment changed scope conflicts.
