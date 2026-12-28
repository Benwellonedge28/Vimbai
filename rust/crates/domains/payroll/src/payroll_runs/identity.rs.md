> **Do not create this Rust file.** `open` in `registry.rs` makes the run's identity from the Book and the reference. Reason and full list: [the folder page](mod.rs.md). The rest of this page is kept as
> design history.

<!-- Original run scope and unique identity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify run key under exact Book/pay period/work scope.

# Does not own

This file does not own paying or applying payroll.

# Invariants

W1/A1 evidence can’t authorize run input W1/A2 despite equal aggregate.

# Integration

~~~text
Original run and exact HR identity refs
   ↓
Original run scope and unique identity
   ↓
Payroll registry
~~~

# Scalability

Index Book, worker and assignment scopes distinctly.

# Determinism

Require original run edition and exact source identities.

# Resource safety

No same-amount identity substitution.

# Errors

RunScopeMismatch.

# Serialization

Keep run ID and qualified input proofs independently.

# Testing

**Proposed; NotRun.** A2 mismatch does not change original run.
