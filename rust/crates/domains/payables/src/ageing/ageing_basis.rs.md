<!-- Choose approved typed age date role; planned design only, no implementation claimed. -->

# Ownership

This file owns Explicit age basis and absent-date status.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

No date fallback on incomplete sources without label.

# Integration

~~~text
Legacy or qualified due/invoice date policy
   ↓
Choose approved typed age date role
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
