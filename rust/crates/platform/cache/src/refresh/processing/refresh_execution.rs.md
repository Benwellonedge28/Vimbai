<!-- Refresh Execution; planned design only, no implementation claimed. -->

# Ownership

This file owns refresh execution scoped evaluation, evidence and result. The pinned owner design declares `src/refresh/processing/refresh_execution.rs` at line 1445.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Publish no qualified replacement until owner readback supplies the required cut and edition.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Refresh Execution
   ↓
Qualified platform result and its separate unsupported or missing evidence state
~~~

# Scalability

Use configured byte, memory and cursor limits without changing the meaning of retained output.

# Determinism

Freeze scope, cutoff, source revision, observation identity and any applicable ordering or threshold policy.

# Resource safety

Use safe Rust; release temporary resources at the owner boundary and do not act on unqualified data.

# Errors

Distinguish MissingEvidence, CapacityExceeded, IncompatibleEdition, Conflict and Incomplete when applicable.

# Serialization

Retain scope, owner evidence, version, explicit missing state and exact values or symbolic labels.

# Testing

**Proposed; NotRun.** Refresh requests source E2 but returns only E1; retain separately labeled E1 and show pending or unavailable E2.
