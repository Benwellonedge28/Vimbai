<!-- Concurrent hold control policy; planned design only, no implementation claimed. -->

# Ownership

This file owns atomic configuration for request conflict and capacity decisions.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Admission must account for already committed amount in the same conditional write and return original outcome for exact retry.

# Integration

~~~text
Approved budget and operation identity
   ↓
Concurrent hold control policy
   ↓
Reservation service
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

policy_rev, head_version and receipt class

# Testing

**Proposed; NotRun.** Two USD60 reservations on USD100 cannot both succeed; exact retry after ack loss does not double-consume.
