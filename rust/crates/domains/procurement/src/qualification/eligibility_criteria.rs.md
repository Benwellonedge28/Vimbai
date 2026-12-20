<!-- Resolve approved assessment requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve approved assessment requirements.

# Does not own

This file does not own The authorities behind pinned sourcing policy, financial settlement, or ledger posting.

# Invariants

An undefined tie rule never selects winner

# Integration

~~~text
Pinned sourcing policy
   ↓
Resolve approved assessment requirements
   ↓
Bid review
~~~

# Scalability

Index or page only scoped eligibility criteria records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing eligibility criteria evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for eligibility criteria

# Testing

**Proposed; NotRun.** Two equal scores need review with grant-scoped values
