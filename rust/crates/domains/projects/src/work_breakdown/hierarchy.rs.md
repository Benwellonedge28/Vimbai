<!-- Acyclic hierarchy owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns represent existing parent-child links distinct from pending reparent proposal.

# Does not own

This file does not own applying invalid graph.

# Invariants

A cannot be reparented below child B; existing owner-accepted graph unchanged.

# Integration

~~~text
Current graph cut and proposed old/new parent
   ↓
Acyclic hierarchy owner evidence
   ↓
Hierarchy review
~~~

# Scalability

Read subtrees under bounded traversal.

# Determinism

Pin expected graph revision.

# Resource safety

Do not treat omitted ancestry as no constraints.

# Errors

CycleDetected, AncestryUnknown.

# Serialization

Store incumbent snapshot and refused proposal refs.

# Testing

**Proposed; NotRun.** Attempt A under B and verify no graph mutation.
