<!-- Label invoice-date basis explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns Invoice-age result only.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Invoice age not necessarily days late.

# Integration

~~~text
Issued date and approved policy
   ↓
Label invoice-date basis explicitly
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

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals.
