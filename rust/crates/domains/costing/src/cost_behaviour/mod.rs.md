<!-- Src Cost Behaviour composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `capacity_dependent_cost.rs`, `cost_behaviour_estimation.rs`, `cost_behaviour_model.rs`, `fixed_cost_profile.rs`, `mixed_cost_profile.rs`, `model_assumptions.rs`, `model_validation.rs`, `nonlinear_cost_profile.rs`, `relevant_range.rs`, `seasonal_cost_profile.rs`, `step_cost_profile.rs`, `variable_cost_profile.rs`. The pinned owner design declares `src/cost_behaviour/mod.rs` at line 720.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Record each classification axis independently. Traceable and controllable are not financial-recognition statuses. An unclassified cost remains visible; a classification update is a new version. Declare only these mapped child interfaces: `capacity_dependent_cost.rs`, `cost_behaviour_estimation.rs`, `cost_behaviour_model.rs`, `fixed_cost_profile.rs`, `mixed_cost_profile.rs`, `model_assumptions.rs`, `model_validation.rs`, `nonlinear_cost_profile.rs`, `relevant_range.rs`, `seasonal_cost_profile.rs`, `step_cost_profile.rs`, `variable_cost_profile.rs`. Registration does not execute work. Preserve child authority for `capacity_dependent_cost.rs`, `cost_behaviour_estimation.rs`, `cost_behaviour_model.rs`, `fixed_cost_profile.rs`, `mixed_cost_profile.rs`, `model_assumptions.rs`, `model_validation.rs`, `nonlinear_cost_profile.rs`, `relevant_range.rs`, `seasonal_cost_profile.rs`, `step_cost_profile.rs`, `variable_cost_profile.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
source costs and classification policy
   ↓
Src Cost Behaviour composition contract
   ↓
cost analysis and eligible model inputs
~~~

# Scalability

No semantic limit is imposed on legitimate cost behaviour module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ClassificationUnknown`, `AxisMismatch`, `PolicyStale`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `CostRecordId`, `ClassificationAxis`, `PolicyRevision`, `EffectivePeriod`, `ClassificationStatus`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** A factory lease is fixed on the behaviour axis but indirect on traceability; applying one dimension must not replace the other or force an accounting treatment. Independently exercise the boundary with `capacity_dependent_cost.rs`, `cost_behaviour_estimation.rs`, `cost_behaviour_model.rs`, `fixed_cost_profile.rs`, `mixed_cost_profile.rs`, `model_assumptions.rs`, `model_validation.rs`, `nonlinear_cost_profile.rs`, `relevant_range.rs`, `seasonal_cost_profile.rs`, `step_cost_profile.rs`, `variable_cost_profile.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
