<!-- Retain unknown due date as distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Undated item and coverage flag.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Do not omit or fallback to posting date.

# Integration

~~~text
Verified bill with absent/invalid due-date evidence
   ↓
Retain unknown due date as distinct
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
