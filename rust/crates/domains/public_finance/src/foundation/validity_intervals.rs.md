<!-- Emergency authority interval; planned design only, no implementation claimed. -->

# Ownership

This file owns half-open authorized effective interval.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Compare approved purpose and instant; fence out at the exclusive end; do not rewrite earlier observations.

# Integration

~~~text
Authorized emergency instrument
   ↓
Emergency authority interval
   ↓
Fiscal qualification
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

effective_start, exclusive_end and time basis

# Testing

**Proposed; NotRun.** Wrong purpose fails before end, same purpose fails at or after end; earlier accepted record remains reproducible.
