<!-- Reproducible scoped dependency order; planned design only, no implementation claimed. -->

# Ownership

This file owns produce valid topological projection for qualified graph.

# Does not own

This file does not own changing graph or hiding incomplete evidence.

# Invariants

A→B→C remains ordered, cyclic or hidden predecessor impacts qualification.

# Integration

~~~text
Authorized immutable graph cut
   ↓
Reproducible scoped dependency order
   ↓
Schedule build
~~~

# Scalability

Use bounded deterministic traversal.

# Determinism

Stable ID sort for independent ties.

# Resource safety

Uncovered edges mark order partial.

# Errors

CycleDetected, CoverageGap.

# Serialization

Store graph revision and ordered scoped nodes.

# Testing

**Proposed; NotRun.** Reject C→A and preserve prior A/B/C order.
