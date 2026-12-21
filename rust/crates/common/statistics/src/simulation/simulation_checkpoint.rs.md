<!-- Simulation checkpoint scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the simulation checkpoint contract for Statistics `simulation`. The pinned owner design declares `src/simulation/simulation_checkpoint.rs` at line 1060.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Persist original version/stream state for deterministic replay. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved statistical scenario and explicit seed
   ↓
Simulation checkpoint scoped evidence
   ↓
Reproducible numeric simulations
~~~

# Scalability

No semantic limit is imposed on legitimate simulation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `simulation_ref`, `model_ref`, `seed_ref`, `budget`, `status`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Capture chunk IDs 1 and 2 in deterministic scenario aggregation. Resume from checkpoint after chunk 2 and assert remaining chunk 3 appears once; checkpoint is not an independent qualified final result.
