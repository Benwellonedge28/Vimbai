<!-- Bind locations to exact offer revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind locations to exact offer revisions.

# Does not own

This file does not own The authorities behind supplier location ids, financial settlement, or ledger posting.

# Invariants

Changed qualified origin cannot reuse original approval

# Integration

~~~text
Supplier location IDs
   ↓
Bind locations to exact offer revisions
   ↓
Offer review
~~~

# Scalability

Index or page only scoped supplier locations records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier locations evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier locations

# Testing

**Proposed; NotRun.** Same display label cannot substitute another location
