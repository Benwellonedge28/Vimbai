<!-- Close only eligible outstanding work; planned design only, no implementation claimed. -->

# Ownership

This file owns Close only eligible outstanding work.

# Does not own

This file does not own The authorities behind qualified disposition and outstanding scope, financial settlement, or ledger posting.

# Invariants

Closure does not erase history or imply refund

# Integration

~~~text
Qualified disposition and outstanding scope
   ↓
Close only eligible outstanding work
   ↓
Purchase history
~~~

# Scalability

Index or page only scoped closure records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing closure evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for closure

# Testing

**Proposed; NotRun.** One credited return stays separate from refund absence
