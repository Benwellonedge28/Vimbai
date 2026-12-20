<!-- Relate scoped parties to participant roles; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate scoped parties to participant roles.

# Does not own

This file does not own The authorities behind identity owner and qualified supplier references, financial settlement, or ledger posting.

# Invariants

Same-name party cannot replace original

# Integration

~~~text
Identity owner and qualified supplier references
   ↓
Relate scoped parties to participant roles
   ↓
Purchase views
~~~

# Scalability

Index or page only scoped participants records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing participants evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for participants

# Testing

**Proposed; NotRun.** Market Supply in two Books remains independently identified
