<!-- Binding capacity and unresolved gap; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified capacity constraints for model estimates.

# Does not own

This file does not own changing production schedule or stock.

# Invariants

Compare measured capacity and compatible units; retain unsatisfied demand rather than clipping output.

# Integration

~~~text
Capacity measurements and model plan
   ↓
Binding capacity and unresolved gap
   ↓
Costing feasibility analysis
~~~

# Scalability

Evaluate configured sparse constraints with bounded continuation.

# Determinism

Pin capacity basis and unit mapping.

# Resource safety

Reject incompatible units before deriving estimates.

# Errors

CapacityUnverified, UnitMismatch.

# Serialization

Emit constraint, request and unresolved gap as separate quantities.

# Testing

**Proposed; NotRun.** 12 units at 1 machine-hour each with 10 hours exposes 10-hour limit and 2-unit gap.
