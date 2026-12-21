<!-- Compare accrued and invoiced portions; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact overlapping amount or unresolved.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Review before qualifying the correlated adjustment, not double-count.

# Integration

~~~text
Approved provisional estimate and eligible bill
   ↓
Compare accrued and invoiced portions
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
