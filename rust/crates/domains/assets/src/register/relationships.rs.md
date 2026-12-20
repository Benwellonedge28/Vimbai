<!-- Bind asset relationships explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped asset and component relationship edges.

# Does not own

This file does not own third-party title decisions.

# Invariants

Resolve edge endpoint by scoped component identity, never equal quantity or value

# Integration

~~~text
Register component intake
   ↓
Bind asset relationships explicitly
   ↓
Component provenance readers
~~~

# Scalability

Index edge direction and bound traversal by request budget

# Determinism

Canonical endpoint order for operation comparison

# Resource safety

Reject crossing Books or unintended self-links

# Errors

RelationshipConflict on same operation with changed endpoints

# Serialization

RelationshipId, parent ID, child ID, edition

# Testing

**Proposed; NotRun.** Two equal-value components stay linked to their original evidence.
