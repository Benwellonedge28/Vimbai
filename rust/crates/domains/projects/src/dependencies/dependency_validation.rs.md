<!-- Exact dependency proposal validation; planned design only, no implementation claimed. -->

# Ownership

This file owns test scoped dependency graph before admission.

# Does not own

This file does not own changing relationship silently.

# Invariants

Proposed C→A in qualified A→B→C invalid; hidden external predecessor unresolved rather than absent.

# Integration

~~~text
Pinned graph and proposed edge
   ↓
Exact dependency proposal validation
   ↓
Edge admission
~~~

# Scalability

Bound traversal and report exhaustion.

# Determinism

Deterministic order and exact graph revision.

# Resource safety

Do not expose unauthorized node IDs.

# Errors

CycleDetected, DependencyUnresolved.

# Serialization

Keep original graph plus refused intent reference.

# Testing

**Proposed; NotRun.** Introduce cycle then verify no changed edge records.
