<!-- Multi-dimension budget line retrieval; planned design only, no implementation claimed. -->

# Ownership

This file owns exact composite dimension tuple of a budget line.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Account match cannot collapse lines with distinct department dimensions; explicit zeros remain material.

# Integration

~~~text
Qualified dimension registry
   ↓
Multi-dimension budget line retrieval
   ↓
Budget line query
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

stable account_id and department_id separate

# Testing

**Proposed; NotRun.** Two lines share account but differ by department; both accessible including zero after revision.
