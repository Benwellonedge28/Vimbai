<!-- Separate supplier disagreement from accepted correction; planned design only, no implementation claimed. -->

# Ownership

This file owns Dispute state with original payable unaffected absent independent decision.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

No automatic reduction from request.

# Integration

~~~text
Original invoice and reported dispute refs
   ↓
Separate supplier disagreement from accepted correction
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
