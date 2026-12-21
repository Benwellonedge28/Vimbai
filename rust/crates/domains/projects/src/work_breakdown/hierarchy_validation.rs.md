<!-- Reject cyclic reparenting; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify scoped acyclic work hierarchy.

# Does not own

This file does not own authorizing replacement of scope or work estimates.

# Invariants

Moving A below child B is rejected before mutation.

# Integration

~~~text
Versioned graph and reparent candidate
   ↓
Reject cyclic reparenting
   ↓
Work breakdown owner
~~~

# Scalability

Traverse bounded graph with explicit exhaustion.

# Determinism

Use stable node ordering and pinned current parent.

# Resource safety

No write on unresolved ancestry.

# Errors

CycleDetected, HierarchyUnverified.

# Serialization

Keep edge request and graph edition.

# Testing

**Proposed; NotRun.** Attempt A under B and retain original hierarchy.
