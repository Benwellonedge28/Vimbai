<!-- Src Integration Analytics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `analysis_reference.rs`, `comparison_population.rs`. The pinned owner design declares `src/integration/analytics/mod.rs` at line 2628.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`analysis_reference`, `comparison_population`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `analysis_reference.rs`, `comparison_population.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Analytics results and source populations
   ↓
Src Integration Analytics interface composition
   ↓
Departmental review
~~~

# Scalability

No semantic limit is imposed on valid integration/analytics records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `analysis_ref`, `population_ref`, `vintage`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Model and measurement applicability (NotRun). A forecast and a measured result both show 12 with different periods or units; do not qualify them as comparable. Evidence missing for half the population must yield explicitly incomplete coverage; a recommendation, model or environmental target creates no authoritative outcome. For this module, compare closure over `analysis_reference.rs`, `comparison_population.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
