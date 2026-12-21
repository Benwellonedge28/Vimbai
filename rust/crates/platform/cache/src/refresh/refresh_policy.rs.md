<!-- Refresh Policy; planned design only, no implementation claimed. -->

# Ownership

This file owns refresh policy scoped evaluation, evidence and result. The pinned owner design declares `src/refresh/refresh_policy.rs` at line 1429.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

A refresh budget and retry schedule cannot change whether a sample is stale.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Refresh Policy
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

**Proposed; NotRun.** Budget exhausted for a 12-minute-old sample under 10-minute limit returns stale rather than extending the validity window.
