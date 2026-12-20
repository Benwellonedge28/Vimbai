<!-- Write successor draft with immutable parent; planned design only, no implementation claimed. -->

# Ownership

This file owns Write successor draft with immutable parent.

# Does not own

This file does not own The authorities behind expected revision and authorized edit, financial settlement, or ledger posting.

# Invariants

Old approval cannot authorize changed proposal

# Integration

~~~text
Expected revision and authorized edit
   ↓
Write successor draft with immutable parent
   ↓
Purchase review
~~~

# Scalability

Index or page only scoped amend draft records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing amend draft evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for amend draft

# Testing

**Proposed; NotRun.** Supplier change yields stale approval
