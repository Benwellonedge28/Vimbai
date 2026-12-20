<!-- Qualified fallback selection; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluating stated fallback policy against scoped endpoint and original attempt status.

# Does not own

This file does not own executing fallback or inventing retry authority.

# Invariants

Do not pick disabled/stale endpoints or treat unconfirmed acknowledgment as safe to repeat.

# Integration

~~~text
Original attempt, policy and current endpoint status
   ↓
Qualified fallback selection
   ↓
Fallback authorization planner
~~~

# Scalability

Page permitted alternatives only.

# Determinism

Use declared priority and pinned policy revision.

# Resource safety

Never enumerate unrelated contact details.

# Errors

EndpointStale and OriginalOutcomeUnknown block fallback.

# Serialization

Keep endpoint refs and policy/eligibility reasons without raw addresses.

# Testing

**Proposed; NotRun.** Accepted-unconfirmed original plus stale alternative means no fallback dispatch.
