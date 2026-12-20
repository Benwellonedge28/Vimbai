<!-- Project buyer preference record; planned design only, no implementation claimed. -->

# Ownership

This file owns Project buyer preference record.

# Does not own

This file does not own The authorities behind authorized buyer preferences, financial settlement, or ledger posting.

# Invariants

Preference cannot override independent qualification

# Integration

~~~text
Authorized buyer preferences
   ↓
Project buyer preference record
   ↓
Sourcing browse
~~~

# Scalability

Index or page only scoped preferred supplier records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing preferred supplier evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for preferred supplier

# Testing

**Proposed; NotRun.** Preferred vendor not automatically awarded
