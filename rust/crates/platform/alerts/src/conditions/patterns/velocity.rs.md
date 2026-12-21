<!-- Velocity; planned design only, no implementation claimed. -->

# Ownership

This file owns velocity scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/patterns/velocity.rs` at line 641.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Declare event-time window and units; repeated arrivals cannot increase observed velocity.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Velocity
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

**Proposed; NotRun.** Two distinct observations in the same one-minute window plus one duplicate produce 2/minute, while an incomplete window remains unqualified.
