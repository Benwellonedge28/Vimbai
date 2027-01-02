## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `Share`, `WHOLE` and `ConceptMapping::weighted` in `mappings/mapping.rs`; weights plan and never move money.

<!-- Allocation weight coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns validating presence of evidence for required source-to-target allocation legs.

# Does not own

This file does not own setting weights or authorizing rollups.

# Invariants

Complete target coverage requires qualified weights for required targets; absence is not zero.

# Integration

~~~text
Declared mapping targets and reviewed weights
   ↓
Allocation weight coverage
   ↓
Classification aggregate gate
~~~

# Scalability

Stream eligible target refs and gaps.

# Determinism

Pin mapping edition and policy.

# Resource safety

Do not duplicate source amounts while checking coverage.

# Errors

WeightsIncomplete and IneligibleTarget differ.

# Serialization

Store expected and qualified target count plus visible gap refs.

# Testing

**Proposed; NotRun.** Two target edges without weights stay unresolved and amounts are not duplicated.
