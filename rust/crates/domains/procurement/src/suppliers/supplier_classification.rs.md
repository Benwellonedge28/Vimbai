<!-- Classify vendor records; planned design only, no implementation claimed. -->

# Ownership

This file owns Classify vendor records.

# Does not own

This file does not own The authorities behind qualified taxonomy and vendor facts, financial settlement, or ledger posting.

# Invariants

A category cannot suspend or approve eligibility

# Integration

~~~text
Qualified taxonomy and vendor facts
   ↓
Classify vendor records
   ↓
Vendor browse
~~~

# Scalability

Index or page only scoped supplier classification records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier classification evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier classification

# Testing

**Proposed; NotRun.** Risk label does not mutate eligibility
