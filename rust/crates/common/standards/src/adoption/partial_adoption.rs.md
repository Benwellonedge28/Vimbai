## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `AdoptionMethod::Partial` and `Modified`.

<!-- Partial adoption requirement bindings; planned design only, no implementation claimed. -->

# Ownership

This file owns linking approved adopted requirements without inferring uncovered ones.

# Does not own

This file does not own approving readiness, applicability or compliance by percentage.

# Invariants

Mapped and unresolved requirements remain independently countable; partial adoption cannot establish full conformance.

# Integration

~~~text
Frozen requirement list and reviewed mappings
   ↓
Partial adoption requirement bindings
   ↓
Coverage review
~~~

# Scalability

Page scoped mappings and gaps.

# Determinism

Pin exact editions and normalized one-to-one or qualified multi mappings.

# Resource safety

Don't expose restricted clause content in summary.

# Errors

UnmappedRequirement and ScopeMismatch differ.

# Serialization

Persist selected clause identities with resolution coverage.

# Testing

**Proposed; NotRun.** 8/10 mapped leaves two unresolved with no full conformance claim.
