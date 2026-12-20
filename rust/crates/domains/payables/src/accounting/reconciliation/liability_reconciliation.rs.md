<!-- Prevent duplicated liability from receipt estimate plus bill; planned design only, no implementation claimed. -->

# Ownership

This file owns Linked and potentially matched without auto closure.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Do not count USD200 for same underlying USD100.

# Integration

~~~text
Exact accrual and later invoice references
   ↓
Prevent duplicated liability from receipt estimate plus bill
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
