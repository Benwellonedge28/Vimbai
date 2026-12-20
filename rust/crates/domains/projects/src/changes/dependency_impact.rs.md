<!-- Dependency change impact review; planned design only, no implementation claimed. -->

# Ownership

This file owns project affected dependencies for stale or changed baseline.

# Does not own

This file does not own updating graph by inference.

# Invariants

When B supersedes A, dependent schedule and cost assertions require new qualification rather than rebuild and apply silently.

# Integration

~~~text
Versioned baseline comparison and pinned dependency graph
   ↓
Dependency change impact review
   ↓
Change impact review
~~~

# Scalability

Traverse disclosed affected subgraph under budgets.

# Determinism

Use frozen graph revision and canonical ordering.

# Resource safety

Do not disclose hidden edges or modify state.

# Errors

DependencyCoverageUnknown.

# Serialization

Keep old and new graph snapshot references.

# Testing

**Proposed; NotRun.** Stale A change with impacted dependency leaves B untouched.
