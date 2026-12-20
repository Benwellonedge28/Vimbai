<!-- Threshold Crossing; planned design only, no implementation claimed. -->

# Ownership

This file owns threshold crossing scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/threshold/threshold_crossing.rs` at line 600.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

A crossing requires comparably qualified observations on either side, not just one above threshold.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Threshold Crossing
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

**Proposed; NotRun.** Below 9 then 11 at threshold 10 qualifies crossing; 11 alone with predecessor unavailable does not.
