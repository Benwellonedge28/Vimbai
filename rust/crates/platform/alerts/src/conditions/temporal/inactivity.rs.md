<!-- Inactivity; planned design only, no implementation claimed. -->

# Ownership

This file owns inactivity scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/temporal/inactivity.rs` at line 634.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Inactivity requires an observed complete interval, not merely absence of an arrival.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Inactivity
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

**Proposed; NotRun.** No records within a complete day permits a zero-traffic observation; missing day coverage stays Unknown.
