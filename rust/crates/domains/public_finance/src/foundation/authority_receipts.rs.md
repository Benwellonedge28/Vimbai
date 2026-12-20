<!-- Authority receipt classification; planned design only, no implementation claimed. -->

# Ownership

This file owns approval evidence reference and independent posting status.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

An approved authority receipt never establishes a spend receipt; absent posting stays Unverified.

# Integration

~~~text
Appropriation authority
   ↓
Authority receipt classification
   ↓
Oversight
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

receipt_ref and posting_status independently

# Testing

**Proposed; NotRun.** Approval exists with valid attachment but no spending receipt; do not display posted or complete.
