<!-- Typed metric dependency validation; planned design only, no implementation claimed. -->

# Ownership

This file owns validation of versioned metric graph and dependency edges.

# Does not own

This file does not own reusable arithmetic or source writes.

# Invariants

Reject cycles and incompatible result types before evaluation. Corrections do not rewrite issued snapshots.

# Integration

~~~text
Metric definitions
   ↓
Typed metric dependency validation
   ↓
Metric planner
~~~

# Scalability

Traverse with a caller-provided budget.

# Determinism

Pin node versions and stable traversal.

# Resource safety

Reject bad graph before accessing source data.

# Errors

DependencyCycle and IncompatibleUnit differ.

# Serialization

Serialize typed versioned nodes and edges.

# Testing

**Proposed; NotRun.** Reject A→B→A and a direct addition of amount and duration.
