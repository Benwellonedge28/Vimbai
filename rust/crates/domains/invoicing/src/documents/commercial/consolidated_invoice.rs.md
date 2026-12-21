<!-- Include eligible source rows only; planned design only, no implementation claimed. -->

# Ownership

This file owns Native consolidated candidate and explicit gaps.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Ten observed and seven accepted at USD2 supports USD14 only.

# Integration

~~~text
Exact covered agreed sources and accepted quantities
   ↓
Include eligible source rows only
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

**Proposed; NotRun.** Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone.
