<!-- Reproduce historical mappings; planned design only, no implementation claimed. -->

# Ownership

This file owns As-of projection.

# Does not own

This file does not own Applying new mappings retroactively.

# Invariants

Keep effective mapping revisions; legacy data not replaced by equal totals.

# Integration

~~~text
Historical feed snapshots
   ↓
Reproduce historical mappings
   ↓
Historical view
~~~

# Scalability

Page frozen data.

# Determinism

Pin mapped account IDs.

# Resource safety

No latest fallback.

# Errors

HistoricalMappingMissing.

# Serialization

Historical version and IDs.

# Testing

**Proposed; NotRun.** Same totals, different account mapping blocks cutover.
