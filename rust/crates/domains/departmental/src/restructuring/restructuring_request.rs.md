<!-- Formal restructure request proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns record versioned proposed merger and its exact outstanding scope.

# Does not own

This file does not own committing merger or replaying implementation.

# Invariants

Proposal changes after approval require exact re-review; route no unqualified open obligations.

# Integration

~~~text
Original departments and proposal/authority scope
   ↓
Formal restructure request proposal
   ↓
Workshop review
~~~

# Scalability

Page proposed mapping slots by identity.

# Determinism

Pin canonical request digest.

# Resource safety

No write from proposal acceptance alone.

# Errors

RequestUnverified, ApprovalStale.

# Serialization

Persist changed and original proposals with audit links.

# Testing

**Proposed; NotRun.** Edit after approval and no mutation to original departments.
