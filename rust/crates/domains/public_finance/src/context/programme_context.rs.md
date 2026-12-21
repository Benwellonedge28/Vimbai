<!-- Restricted programme allocation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns program eligibility, exact approved portion and unassigned remainder.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Allocate only to matching programme; missing receipt cannot mark external funds received.

# Integration

~~~text
Grant terms and programme evidence
   ↓
Restricted programme allocation scope
   ↓
Grant allocation records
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

programme_id, amount, eligibility and receipt states

# Testing

**Proposed; NotRun.** USD100 allocated60 and30 to eligible programmes leaves USD10; outgoing60 unconfirmed without recipient evidence.
