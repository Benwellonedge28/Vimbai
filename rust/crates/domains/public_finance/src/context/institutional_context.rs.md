<!-- Institution counterparty role pin; planned design only, no implementation claimed. -->

# Ownership

This file owns institution and role-qualified counterparty identity.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Equal totals do not repair a mapping to the wrong counterparty; reconciliation blocks item without journal effects.

# Integration

~~~text
Institute and counterparty owners
   ↓
Institution counterparty role pin
   ↓
Fiscal consolidation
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

institution_id, party_id and verified role revision

# Testing

**Proposed; NotRun.** Equal snapshot totals with wrong loan counterparty block that elimination.
