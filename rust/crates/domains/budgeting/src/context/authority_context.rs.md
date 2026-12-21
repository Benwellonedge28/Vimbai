<!-- Edition-qualified approval context; planned design only, no implementation claimed. -->

# Ownership

This file owns effective decision context for pinned budget edition.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

R1 approval applies only to R1; R2 mutation enters unapproved until its own evidence qualifies.

# Integration

~~~text
Approval owner
   ↓
Edition-qualified approval context
   ↓
Edition admission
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

authority_decision_ref and edition_id

# Testing

**Proposed; NotRun.** R1 approved and amount changed in R2; R2 unapproved and prior statement unchanged.
