<!-- Separate lender view from verified draw; planned design only, no implementation claimed. -->

# Ownership

This file owns Limit/draw distinction with original refs.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Undrawn amount is not observed cash or authorization to borrow.

# Integration

~~~text
Approved limit and independently observed amount
   ↓
Separate lender view from verified draw
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization.
