<!-- Directed graph evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the directed graph fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/graph/directed_graph.rs` at line 447.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Construct edges by declared IDs, reject duplicate nodes with divergent descriptors, and do not infer edges from wall-clock submission.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Directed graph evidence contract
   ↓
The scoped evidence consumer and proposed regression harness
~~~

# Scalability

Use provisioned processing budgets; show unfinished coverage rather than changing a prior qualified record.

# Determinism

Freeze the scoped observation and owner version before comparing; stable identifiers distinguish original and later evidence.

# Resource safety

Use bounded safe Rust fixtures with isolated in-process resources and no live provider calls.

# Errors

Distinguish unsupported input, incomplete coverage, conflicting result and unavailable source evidence.

# Serialization

Keep stable record identity, scope, observed edition and explicit outcome separate; unknown does not encode success.

# Testing

**Proposed; NotRun.** List A to B and independent C with typed identities; renaming a display label cannot silently add a dependency or make a missing node complete.
