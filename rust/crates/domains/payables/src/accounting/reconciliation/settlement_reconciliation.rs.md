<!-- Check original applied rather than observed debit; planned design only, no implementation claimed. -->

# Ownership

This file owns Owner balance remains USD100 or becomes USD70 based on evidence.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

No external action or implicit journal.

# Integration

~~~text
USD30 external observation and qualified AP application status
   ↓
Check original applied rather than observed debit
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.
