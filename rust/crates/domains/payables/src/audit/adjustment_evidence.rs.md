<!-- Link qualified correction and original separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact adjustment qualification status.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

USD10 request no effect without accepted owner proof.

# Integration

~~~text
Original amount, independent approval and correction evidence
   ↓
Link qualified correction and original separately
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

**Proposed; NotRun.** A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence.
