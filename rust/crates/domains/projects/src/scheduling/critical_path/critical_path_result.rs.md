<!-- Critical path pinned to complete schedule; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned path and deadline feasibility.

# Does not own

This file does not own releasing work or changing planned durations.

# Invariants

Pin complete dependency graph, durations and calendar. Preserve equal critical alternatives and report infeasible deadline separately without changing input durations. Incremental computation must match a fresh computation under same cut.

# Integration

~~~text
Qualified schedule graph and calendar
   ↓
Critical path pinned to complete schedule
   ↓
Planning review
~~~

# Scalability

Bound graph traversal and report incomplete work.

# Determinism

Freeze graph, calendar and stable result order.

# Resource safety

No release on cycles or unknown dependencies.

# Errors

GraphIncomplete, DependencyCycle, DeadlineInfeasible.

# Serialization

Exact graph/calendar editions, path IDs and date feasibility.

# Testing

**Proposed; NotRun.** A duration 2 then B duration 3 finishes at 5. Deadline 4 infeasible; incremental matches full run.
