<!-- Exact zero versus missing money; planned design only, no implementation claimed. -->

# Ownership

This file owns exact native money and explicit available/unavailable representation.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Budget zero stays numeric zero but cannot serve as relative variance denominator.

# Integration

~~~text
Approved budget amount and matched actual
   ↓
Exact zero versus missing money
   ↓
Variance evaluation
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

currency and exact decimal plus relative availability enum

# Testing

**Proposed; NotRun.** Budget0/actual15 yields absolute15 and undefined relative percentage.
