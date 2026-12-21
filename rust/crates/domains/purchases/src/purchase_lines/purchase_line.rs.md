<!-- Bind frozen line and stage evidence references; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind frozen line and stage evidence references.

# Does not own

This file does not own The authorities behind order and independent receipt authority, financial settlement, or ledger posting.

# Invariants

Ordered, received, accepted and held quantity each conserve their own basis

# Integration

~~~text
Order and independent receipt authority
   ↓
Bind frozen line and stage evidence references
   ↓
Matching read model
~~~

# Scalability

Index or page only scoped purchase line records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase line evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase line

# Testing

**Proposed; NotRun.** Ten received, nine accepted and one held
