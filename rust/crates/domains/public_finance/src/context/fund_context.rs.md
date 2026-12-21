<!-- Grant allocation residual ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped exact residual for restricted source fund.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Conserve original amount across assigned and unassigned portions at same cut; do not imply recipient receipt.

# Integration

~~~text
Grant grantor and award record
   ↓
Grant allocation residual ownership
   ↓
Restricted fund view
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

source_grant_id and exact residual money

# Testing

**Proposed; NotRun.** 60 plus30 out of100 yields residual10; no eligible grant change from missing recipient evidence.
