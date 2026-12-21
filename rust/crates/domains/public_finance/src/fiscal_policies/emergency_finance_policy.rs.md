<!-- Emergency-purpose policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns eligible purpose and operative instrument reference.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

A new purpose cannot inherit authority merely from equal monetary capacity or emergency label.

# Integration

~~~text
Qualified policy and instrument
   ↓
Emergency-purpose policy binding
   ↓
Emergency authorization recordkeeping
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

policy_rev, requested_purpose and decision reason

# Testing

**Proposed; NotRun.** Equal approved amount but different stated purpose refuses; original decision stays visible.
