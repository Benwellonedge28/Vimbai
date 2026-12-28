## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is the targets of `ConceptMapping` in `mappings/mapping.rs`.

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
