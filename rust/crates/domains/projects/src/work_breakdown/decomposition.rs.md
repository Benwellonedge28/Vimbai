<!-- Preserve scope across decomposition; planned design only, no implementation claimed. -->

# Ownership

This file owns decompose planning package into distinct original linked parts.

# Does not own

This file does not own authorizing work or discarding earlier scope.

# Invariants

Prior accepted leaf work remains once and parent package stays historic.

# Integration

~~~text
Approved package and new scoped child definitions
   ↓
Preserve scope across decomposition
   ↓
Work breakdown owner
~~~

# Scalability

Traverse partitioned work packages.

# Determinism

Pin package revision and leaf lineage map.

# Resource safety

No mutation for inconsistent sums/edges.

# Errors

DecompositionMismatch.

# Serialization

Keep predecessor and chosen leaf IDs.

# Testing

**Proposed; NotRun.** Rewrite package layout while preserving all accepted leaf IDs once.
