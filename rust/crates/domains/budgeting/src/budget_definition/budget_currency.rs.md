<!-- Native planning currency retention; planned design only, no implementation claimed. -->

# Ownership

This file owns typed basket and optional translated projection.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Never merge native currencies; converted view binds approved quote, exactly recorded orientation and same effective cut.

# Integration

~~~text
Currency evidence and qualified rate
   ↓
Native planning currency retention
   ↓
Forecast reader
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

native components and separate marked projected equivalent

# Testing

**Proposed; NotRun.** USD100 and EUR100 remain separate; 1.20 USD/EUR yields USD220 projected without accounting effect.
