<!-- Activation dependency cycles; planned design only, no implementation claimed. -->

# Ownership

This file owns detecting qualified dependency cycles ahead of activation.

# Does not own

This file does not own executing capabilities or resolving optional availability.

# Invariants

Reject actual cycles before changing active catalogue; optional degradation is separately evaluated.

# Integration

~~~text
Versioned capability dependency graph
   ↓
Activation dependency cycles
   ↓
Activation planner
~~~

# Scalability

Traverse in bounded batches with explicit exhaustion.

# Determinism

Use stable node ordering and report a reproducible cycle path.

# Resource safety

No activation effect until validation finishes.

# Errors

CycleDetected differs from Exhausted and UnresolvedDependency.

# Serialization

Persist graph revision and valid scoped cycle references.

# Testing

**Proposed; NotRun.** A→B→A changes neither provider nor catalogue.
