<!-- Statistics discrete event simulation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the discrete event simulation contract for Statistics `simulation`. Planned Rust target `src/simulation/discrete_event_simulation.rs`. The pinned Statistics design declares it at source line 1029; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Model benign business queues only under explicit transition/data assumptions. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved statistical scenario and explicit seed
   ↓
Statistics discrete event simulation contract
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

**Proposed; NotRun.** **Reproducible simulation and sampling (NotRun).** A qualified nonsecurity bootstrap run with explicit seed, partition and model editions repeats the same reference draws for its pinned backend. A partial or cancelled run retains checkpoint/coverage, not a complete confidence interval. A differing seed or plan is a separate result. Sensitive keys and unapproved individual data are not eligible inputs. Verify the discrete event simulation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
