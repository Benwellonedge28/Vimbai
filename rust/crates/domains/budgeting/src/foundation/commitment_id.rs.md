<!-- Commitment receipt lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns stable identifier and original reservation mapping.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Operation retries resolve original promise; distinct commands contend for same scoped capacity.

# Integration

~~~text
Accepted reservation
   ↓
Commitment receipt lineage
   ↓
Commitment reader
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

commitment_id and originating operation binding

# Testing

**Proposed; NotRun.** When two USD60 requests race approved100, one commits; lost ack returns only that receipt.
