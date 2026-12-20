<!-- Preserve source-qualified vendor snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve source-qualified vendor snapshot.

# Does not own

This file does not own The authorities behind party registry and exact source evidence, financial settlement, or ledger posting.

# Invariants

Profile change cannot overwrite or promote old approval

# Integration

~~~text
Party registry and exact source evidence
   ↓
Preserve source-qualified vendor snapshot
   ↓
Historic purchase views
~~~

# Scalability

Index or page only scoped supplier snapshot records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier snapshot evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier snapshot

# Testing

**Proposed; NotRun.** Hustle upgrade preserves history and never grants Company access
