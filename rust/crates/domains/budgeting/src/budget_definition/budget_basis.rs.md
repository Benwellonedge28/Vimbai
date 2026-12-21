<!-- Actual evidence basis; planned design only, no implementation claimed. -->

# Ownership

This file owns classification of estimate and qualified actual before report aggregation.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Budget figure, receipt observation and accepted owner actual remain separate. Only actuals with independent evidence aggregate.

# Integration

~~~text
Accounting actual owner and approved plan
   ↓
Actual evidence basis
   ↓
Variance snapshot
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

budget, actual, pending fields with exact money and evidence refs

# Testing

**Proposed; NotRun.** Approved100 actual70 unverified20 => 70 actual and pending20, not90.
