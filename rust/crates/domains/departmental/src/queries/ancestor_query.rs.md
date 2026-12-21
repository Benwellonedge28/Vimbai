<!-- Scoped operational ancestor traversal; planned design only, no implementation claimed. -->

# Ownership

This file owns walk qualified structural hierarchy only.

# Does not own

This file does not own treating matrix edges as parents.

# Invariants

Functional link not an ancestor edge, and unresolved/hidden parent doesn't mean root.

# Integration

~~~text
Authorized graph snapshot and node identity
   ↓
Scoped operational ancestor traversal
   ↓
Hierarchy review
~~~

# Scalability

Bound traversal with resumable exact graph cut.

# Determinism

Use ordered stable ancestor refs.

# Resource safety

No visibility leakage via hidden node IDs/counts.

# Errors

ParentCoverageUnknown.

# Serialization

Return authorized ancestors and completeness status.

# Testing

**Proposed; NotRun.** Add functional link and verify unchanged ancestors.
