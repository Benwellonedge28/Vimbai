<!-- Budget data scope parity; planned design only, no implementation claimed. -->

# Ownership

This file owns exact Book and dimension perimeter tuple.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Same economics cannot validate a projection whose scoped identity or lineage differs.

# Integration

~~~text
Book owner and pinned budget
   ↓
Budget data scope parity
   ↓
Cutover review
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

book_id and scope edition

# Testing

**Proposed; NotRun.** Two equal-valued projections, one foreign Book, refuse qualified cutover and preserve old reader.
