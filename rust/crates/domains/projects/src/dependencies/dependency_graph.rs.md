<!-- Dependency cycle admission; planned design only, no implementation claimed. -->

# Ownership

This file owns validate versioned relationship graph.

# Does not own

This file does not own authorizing external work or exposing hidden dependencies.

# Invariants

A to B to C must reject C to A before mutation; hidden predecessor remains unresolved.

# Integration

~~~text
Scoped graph and proposed edge
   ↓
Dependency cycle admission
   ↓
Dependency owner
~~~

# Scalability

Check bounded scoped graph with explicit exhaustion.

# Determinism

Pin graph revision and deterministic traversal.

# Resource safety

Do not return hidden predecessor identifiers.

# Errors

CycleDetected and DependencyUnresolved.

# Serialization

Persist stable edge IDs and safe scope-qualified result.

# Testing

**Proposed; NotRun.** Cycle leaves original graph unchanged; inaccessible predecessor is not no dependency.
