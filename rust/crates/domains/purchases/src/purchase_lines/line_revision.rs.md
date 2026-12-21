<!-- Retain immutable line revision chain; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain immutable line revision chain.

# Does not own

This file does not own The authorities behind expected line version and authorized update, financial settlement, or ledger posting.

# Invariants

Successor price change never qualifies under old proof

# Integration

~~~text
Expected line version and authorized update
   ↓
Retain immutable line revision chain
   ↓
Purchase matching history
~~~

# Scalability

Index or page only scoped line revision records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing line revision evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for line revision

# Testing

**Proposed; NotRun.** Stale approval fails on V2 while V1 remains readable
