<!-- Freshness Requirement; planned design only, no implementation claimed. -->

# Ownership

This file owns freshness requirement scoped evaluation, evidence and result. The pinned owner design declares `src/freshness/freshness_requirement.rs` at line 1041.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Requirements bind allowed freshness age to a declared evaluation window and reducer scope.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Freshness Requirement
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

**Proposed; NotRun.** A scope permits prior 10 minute window; value age 9 qualifies, age 11 is stale, missing timestamp remains unknown.
