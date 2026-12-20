<!-- Audit population coverage by exact scope; planned design only, no implementation claimed. -->

# Ownership

This file owns comparing required population entries to qualified observations.

# Does not own

This file does not own asserting correctness from valid per-item checks or accepting foreign snapshots.

# Invariants

A complete snapshot from another engagement cannot qualify current evidence. Coverage must match exact required identities and time.

# Integration

~~~text
Frozen expected population and evidence refs
   ↓
Audit population coverage by exact scope
   ↓
Population verification gate
~~~

# Scalability

Stream ordered coverage and explicit gaps.

# Determinism

Pin scope, cutoff and required sequence criteria.

# Resource safety

Only authorized refs contribute to diagnostic output.

# Errors

CoverageGap, ScopeMismatch and NotRun differ.

# Serialization

Store expected/covered counts and approved reference IDs.

# Testing

**Proposed; NotRun.** 11 of 12 confirmed records remains incomplete even with intact bytes.
