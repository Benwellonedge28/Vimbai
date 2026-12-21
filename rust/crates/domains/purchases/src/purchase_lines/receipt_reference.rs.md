<!-- Link receipt event and named line; planned design only, no implementation claimed. -->

# Ownership

This file owns Link receipt event and named line.

# Does not own

This file does not own The authorities behind warehouse receipt and original line, financial settlement, or ledger posting.

# Invariants

Same receipt observed twice does not add accepted units

# Integration

~~~text
Warehouse receipt and original line
   ↓
Link receipt event and named line
   ↓
Match setup
~~~

# Scalability

Index or page only scoped receipt reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing receipt reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for receipt reference

# Testing

**Proposed; NotRun.** Repeat ten received and nine accepted with no increment
