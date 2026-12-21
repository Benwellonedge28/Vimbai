<!-- Complete scoped budget pagination; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized snapshot read with stable continuation.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Resume original snapshot and stable sort only. A page cap is not a total cap. Cancelled never claims completion.

# Integration

~~~text
Qualified scoped query
   ↓
Complete scoped budget pagination
   ↓
Budget register readers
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

cut_id, cursor and explicit coverage

# Testing

**Proposed; NotRun.** Two pages of 501 give 501 rows; cancellation returns incomplete, not zero.
