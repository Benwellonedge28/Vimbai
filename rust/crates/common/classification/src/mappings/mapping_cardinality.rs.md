<!-- Crosswalk direction and cardinality; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying the relationship topology independently of quantity allocation.

# Does not own

This file does not own inventing split weights or copying measures to targets.

# Invariants

One-to-many does not authorize spending or duplicate values. Report candidate target set separately from allocation evidence.

# Integration

~~~text
Approved mapping edges
   ↓
Crosswalk direction and cardinality
   ↓
Rollup eligibility checker
~~~

# Scalability

Measure by scoped relations with paged edges.

# Determinism

Freeze ordered mappings and direction.

# Resource safety

Unqualified graph cannot emit authoritative rollup.

# Errors

MultiplicityUnknown and AllocationRequired differ.

# Serialization

Serialize source/target cardinality and separate allocation evidence scope.

# Testing

**Proposed; NotRun.** One source with two targets and no weights produces unresolved allocation.
