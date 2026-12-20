<!-- Maintain stage-qualified acquisition aggregate; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain stage-qualified acquisition aggregate.

# Does not own

This file does not own The authorities behind warehouse and inspection proofs, financial settlement, or ledger posting.

# Invariants

Warehouse receipt and inspection acceptance are independent

# Integration

~~~text
Warehouse and inspection proofs
   ↓
Maintain stage-qualified acquisition aggregate
   ↓
Purchase view
~~~

# Scalability

Index or page only scoped purchase records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase

# Testing

**Proposed; NotRun.** Ten received and nine accepted remain distinct
