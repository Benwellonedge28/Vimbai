<!-- Later enactment isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns version pin for enacted authority.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

The enacted increase applies only to the later approved edition, never retroactively to prior decisions.

# Integration

~~~text
Enactment evidence owner
   ↓
Later enactment isolation
   ↓
Authority readers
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

edition, predecessor, approved effective interval

# Testing

**Proposed; NotRun.** USD100 enacted first edition stays 100; USD20 approved increase creates later 120 edition.
