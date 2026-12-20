<!-- Relate offerings to scoped vendor; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate offerings to scoped vendor.

# Does not own

This file does not own The authorities behind catalogue offering edition, financial settlement, or ledger posting.

# Invariants

Availability never implies physical receipt

# Integration

~~~text
Catalogue offering edition
   ↓
Relate offerings to scoped vendor
   ↓
Procurement planning
~~~

# Scalability

Index or page only scoped supplier offerings records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier offerings evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier offerings

# Testing

**Proposed; NotRun.** Twelve offered do not qualify ten delivered or nine accepted
