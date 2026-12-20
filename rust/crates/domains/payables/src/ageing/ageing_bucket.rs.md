<!-- Preserve mutually exclusive age bounds; planned design only, no implementation claimed. -->

# Ownership

This file owns One bucket or explicit unclassified.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

No silently applying zero-age to undated entries.

# Integration

~~~text
Versioned thresholds and exact local days
   ↓
Preserve mutually exclusive age bounds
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
