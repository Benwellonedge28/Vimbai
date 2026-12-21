<!-- Prior structure as-of view; planned design only, no implementation claimed. -->

# Ownership

This file owns retain dated acyclic hierarchy snapshots distinct from matrix oversight.

# Does not own

This file does not own re-parenting or granting access.

# Invariants

Reparenting creates new revision; original reporting snapshot stays reconstructible, functional link isn't containment.

# Integration

~~~text
Previous/new structure and qualified effective decision
   ↓
Prior structure as-of view
   ↓
Historical structure view
~~~

# Scalability

Page scoped hierarchy partitions.

# Determinism

Bind version and effective cut.

# Resource safety

No inferred grants from structure shape.

# Errors

StructureVersionUnknown.

# Serialization

Retain old and new ID/edge sets.

# Testing

**Proposed; NotRun.** Observe old parent after approved reparent without grant changes.
