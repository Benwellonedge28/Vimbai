<!-- Separate pending recognition from owner authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns separate pending recognition from owner authorization for StatusRevision and qualified Accounting receipt.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

A legacy estimate cannot transition state to Recognized

# Integration

~~~text
Scoped StatusRevision and qualified Accounting receipt
   ↓
Separate pending recognition from owner authorization
   ↓
Authorized state machine review
~~~

# Scalability

Use scoped state machine indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous state machine status.

# Serialization

Versioned scope, StatusRevision and qualified Accounting receipt, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Omitted probability leaves new assessment pending.
