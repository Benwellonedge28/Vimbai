<!-- Validate exact quantity unit basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate exact quantity unit basis.

# Does not own

This file does not own The authorities behind common unit edition and exact quantities, financial settlement, or ledger posting.

# Invariants

Different units need explicitly allowed conversion proof

# Integration

~~~text
Common unit edition and exact quantities
   ↓
Validate exact quantity unit basis
   ↓
Match preflight
~~~

# Scalability

Index or page only scoped unit reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing unit reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for unit reference

# Testing

**Proposed; NotRun.** Wrong unit fails before monetary tolerance
