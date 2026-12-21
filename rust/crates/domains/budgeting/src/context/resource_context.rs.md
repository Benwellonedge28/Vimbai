<!-- Cancellable budget query context; planned design only, no implementation claimed. -->

# Ownership

This file owns resource limits and explicit completion basis.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Page and continuation operate under fixed cut and current authority; budget exhaustion returns incomplete coverage.

# Integration

~~~text
Authorized query runtime
   ↓
Cancellable budget query context
   ↓
Budget projection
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

resource_profile_id, continuity token and completeness enum

# Testing

**Proposed; NotRun.** 501 split across two pages unchanged; canceled read provides no certified total.
