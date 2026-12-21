<!-- Scope vendor pointer; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope vendor pointer.

# Does not own

This file does not own The authorities behind supplier records, financial settlement, or ledger posting.

# Invariants

Never rebind equal-total award to changed supplier

# Integration

~~~text
Supplier records
   ↓
Scope vendor pointer
   ↓
Award review
~~~

# Scalability

Index or page only scoped supplier reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier reference

# Testing

**Proposed; NotRun.** Wrong supplier blocks despite equal amount
