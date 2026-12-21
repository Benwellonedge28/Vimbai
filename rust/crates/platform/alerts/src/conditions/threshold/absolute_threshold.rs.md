<!-- Absolute Threshold; planned design only, no implementation claimed. -->

# Ownership

This file owns absolute threshold scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/threshold/absolute_threshold.rs` at line 595.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Compare exact measured value and threshold in compatible units; no unitless qualification.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Absolute Threshold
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

**Proposed; NotRun.** Under strict greater-than at 100 kg, 100 kg is false and 100.01 kg true; 101 m is incompatible.
