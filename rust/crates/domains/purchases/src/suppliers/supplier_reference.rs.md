<!-- Resolve scoped vendor identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve scoped vendor identity.

# Does not own

This file does not own The authorities behind verified party record and buyer access, financial settlement, or ledger posting.

# Invariants

Identical names can't collapse vendor IDs between Books

# Integration

~~~text
Verified party record and buyer access
   ↓
Resolve scoped vendor identity
   ↓
Purchases input validation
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

**Proposed; NotRun.** Market Supply in two Books remains distinct
