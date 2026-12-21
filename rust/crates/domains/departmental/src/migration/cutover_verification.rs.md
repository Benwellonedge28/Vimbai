<!-- Department cutover preserves allocation recipients; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification of scoped historical identity and allocation relationships.

# Does not own

This file does not own reauthorizing old decisions, changing history or posting.

# Invariants

Verify historical recipient and source record mapping by scoped immutable IDs, exact role and period, plus owner evidence. Counts and total amount cannot detect crossed links; keep earlier route active until approved verified target.

# Integration

~~~text
Legacy snapshot and candidate mapping
   ↓
Department cutover preserves allocation recipients
   ↓
Cutover owner
~~~

# Scalability

Compare ordered scoped links and report missing/extra/mismatched.

# Determinism

Pin editions of snapshots and map.

# Resource safety

Keep candidate isolated and check reviewer scope.

# Errors

DepartmentMappingMismatch, AllocationLineageChanged, CoverageIncomplete.

# Serialization

Original/target IDs and affected receipt references.

# Testing

**Proposed; NotRun.** Two departments have equal totals and swapped old allocations: block cutover.
