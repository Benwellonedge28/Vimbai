<!-- Preserve supplier term edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve supplier term edition.

# Does not own

This file does not own The authorities behind frozen supplier offer, financial settlement, or ledger posting.

# Invariants

New unit price requires successor approval

# Integration

~~~text
Frozen supplier offer
   ↓
Preserve supplier term edition
   ↓
Order gate
~~~

# Scalability

Index or page only scoped supplier terms records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier terms evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier terms

# Testing

**Proposed; NotRun.** R1 cannot authorize changed price R2
