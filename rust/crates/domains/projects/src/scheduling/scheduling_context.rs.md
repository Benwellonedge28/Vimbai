<!-- Scoped schedule comparison context; planned design only, no implementation claimed. -->

# Ownership

This file owns verify common schedule graph and clock basis.

# Does not own

This file does not own authorizing project start.

# Invariants

Incremental and full calculations only compare at same coverage, dependencies and calendar edition.

# Integration

~~~text
Graph revision, working time and intended comparison cut
   ↓
Scoped schedule comparison context
   ↓
Schedule validation
~~~

# Scalability

Batch snapshot context lookup.

# Determinism

Pin stable cut and disjoint node ordering.

# Resource safety

Unknown predecessor or prior clock edition invalidates comparison.

# Errors

ContextMismatch, CoverageUnknown.

# Serialization

Record exact context IDs and execution scope.

# Testing

**Proposed; NotRun.** Same graph at two calendar versions not equivalent by totals.
