<!-- Schedule revision evidence lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns separate proposed and qualified schedule editions.

# Does not own

This file does not own rewriting feasibility constraints.

# Invariants

Deadline conflict at4 does not rewrite durations 2+3 or current qualified schedule.

# Integration

~~~text
Approved input editions and candidate projection
   ↓
Schedule revision evidence lineage
   ↓
Schedule review
~~~

# Scalability

Recompute affected paths only under qualified source cut.

# Determinism

Require full/incremental identical at same edition.

# Resource safety

Infeasible projection can't change baseline automatically.

# Errors

InfeasibleDeadline, ProjectionMismatch.

# Serialization

Retain input, prior and candidate result refs.

# Testing

**Proposed; NotRun.** Candidate infeasible at4; earliest finish still5.
