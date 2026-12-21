<!-- Convergence monitor scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the convergence monitor contract for Statistics `simulation`. The pinned owner design declares `src/simulation/convergence_monitor.rs` at line 1068.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Track bound and uncertainty independent from number of draws. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved statistical scenario and explicit seed
   ↓
Convergence monitor scoped evidence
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

**Proposed; NotRun.** Fixture reports estimate discrepancies 0.1, 0.02, 0.005 at three checkpoints with study threshold 0.01. It may record reached tolerance at third checkpoint, not before; budget exhaustion before it remains incomplete.
