<!-- Attach recognized accrual to original obligation revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Recognition scoped and explicit unknown.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Receipt and accrual references cannot substitute an invoice.

# Integration

~~~text
Exact correlated source and independent receipt
   ↓
Attach recognized accrual to original obligation revision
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

**Proposed; NotRun.** Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation.
