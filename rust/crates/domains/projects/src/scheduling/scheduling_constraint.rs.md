<!-- Deadline infeasibility; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate approved deadline against exact schedule basis.

# Does not own

This file does not own altering durations or promising execution.

# Invariants

FS A2 then B3 completes at5, constraint4 is infeasible.

# Integration

~~~text
Approved working calendar and A/B schedule
   ↓
Deadline infeasibility
   ↓
Schedule review
~~~

# Scalability

Check scoped constrained paths.

# Determinism

Pin calendar and exact duration basis.

# Resource safety

Never rewrite durations to fit deadline.

# Errors

InfeasibleDeadline.

# Serialization

Record constraint and computed earliest finish as distinct roles.

# Testing

**Proposed; NotRun.** Earliest finish5, cutoff4 remains infeasible.
