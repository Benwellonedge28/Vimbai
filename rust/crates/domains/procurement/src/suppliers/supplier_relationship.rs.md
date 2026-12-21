<!-- Link historical buyer vendor relation; planned design only, no implementation claimed. -->

# Ownership

This file owns Link historical buyer vendor relation.

# Does not own

This file does not own The authorities behind vendor relationship evidence, financial settlement, or ledger posting.

# Invariants

A successor relation never rewrites earlier award

# Integration

~~~text
Vendor relationship evidence
   ↓
Link historical buyer vendor relation
   ↓
Sourcing history
~~~

# Scalability

Index or page only scoped supplier relationship records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier relationship evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier relationship

# Testing

**Proposed; NotRun.** Same names across Books remain distinct
