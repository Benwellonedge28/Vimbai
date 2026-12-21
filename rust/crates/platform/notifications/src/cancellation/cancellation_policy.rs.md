<!-- Cancellation Policy; planned design only, no implementation claimed. -->

# Ownership

This file owns cancellation policy scoped evaluation, evidence and result. The pinned owner design declares `src/cancellation/cancellation_policy.rs` at line 1445.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Resolve policy edition and allowed state transitions before projecting cancellation eligibility.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Cancellation Policy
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

**Proposed; NotRun.** Expired eligibility under old policy and eligible under new edition are distinct; original attempt records original edition and no assumed send.
