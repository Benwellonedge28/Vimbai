<!-- Store declared commercial event date; planned design only, no implementation claimed. -->

# Ownership

This file owns Store declared commercial event date.

# Does not own

This file does not own The authorities behind supplier source record, financial settlement, or ledger posting.

# Invariants

Purchase date never substitutes accepted time

# Integration

~~~text
Supplier source record
   ↓
Store declared commercial event date
   ↓
Commercial reports
~~~

# Scalability

Index or page only scoped purchase date records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase date evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase date

# Testing

**Proposed; NotRun.** Scheduled three and observed two remain separate
