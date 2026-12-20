<!-- Stable budget residual apportionment; planned design only, no implementation claimed. -->

# Ownership

This file owns exact per-recipient output and unallocated residual.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Apply same-cut complete weights by stable IDs. With zero total basis no line assignment qualifies.

# Integration

~~~text
Qualified drivers and approved total
   ↓
Stable budget residual apportionment
   ↓
Allocation preview and admission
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

recipient IDs and exact amounts plus unallocated money

# Testing

**Proposed; NotRun.** 100.01 splits33.34/33.34/33.33; zero basis leaves 100.01 unallocated.
