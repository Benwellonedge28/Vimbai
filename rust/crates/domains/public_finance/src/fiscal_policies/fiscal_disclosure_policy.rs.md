<!-- Public aggregate minimization; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized projection of programme performance.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Only safe scoped aggregates visible publicly; do not expose individual rows or IDs while explaining coverage.

# Integration

~~~text
Disclosure mandate and programme observation
   ↓
Public aggregate minimization
   ↓
Public summary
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

aggregate, period, coverage descriptor

# Testing

**Proposed; NotRun.** Report 73 observed of planned100 with coverage gap and no individual data.
