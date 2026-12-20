<!-- Cycle qualification for reviews; planned design only, no implementation claimed. -->

# Ownership

This file owns detecting unsupported cycles before administrative graph activation.

# Does not own

This file does not own dispatch and approvals.

# Invariants

Validate before effects; loops need an explicitly supported bounded model.

# Integration

~~~text
Scoped review graph
   ↓
Cycle qualification for reviews
   ↓
Graph compiler
~~~

# Scalability

Use iterative bounded traversal.

# Determinism

Order nodes and diagnostics by stable IDs.

# Resource safety

Keep invalid definitions inert.

# Errors

UnsupportedCycle, MissingNode and BudgetExceeded differ.

# Serialization

Store edition and permitted node refs.

# Testing

**Proposed; NotRun.** Adding unsupported back edge stops before any dispatch.
