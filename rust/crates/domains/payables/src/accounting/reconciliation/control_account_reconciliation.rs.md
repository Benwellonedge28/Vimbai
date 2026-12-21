<!-- Align payable detail to original separate ledger basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Identity-matched ties or unexplained gap.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Equal control totals never excuse swapped creditor IDs.

# Integration

~~~text
Qualified AP cohort and scoped Ledger reference
   ↓
Align payable detail to original separate ledger basis
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.
