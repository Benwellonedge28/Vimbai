<!-- Precommit cycle detection; planned design only, no implementation claimed. -->

# Ownership

This file owns find actual cycles in scoped dependency proposal.

# Does not own

This file does not own publishing graph or revealing hidden edges.

# Invariants

Adding C→A to A→B→C is refused before effect; unresolved predecessor not assumed absent.

# Integration

~~~text
Versioned graph with proposed edge
   ↓
Precommit cycle detection
   ↓
Dependency admission
~~~

# Scalability

Budget graph traversal with typed exhaustion.

# Determinism

Deterministic traversal order and fixed cut.

# Resource safety

Exclude unauthorized details from refusal.

# Errors

CycleDetected, CoverageUnknown.

# Serialization

Store qualified scope and opaque cycle witness ref.

# Testing

**Proposed; NotRun.** C→A leaves original graph unchanged.
