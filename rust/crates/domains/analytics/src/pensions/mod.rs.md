<!-- Src Pensions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `demographic_projection_reference.rs`, `funded_ratio_reference.rs`, `funding_position_reference.rs`, `investment_performance_reference.rs`, `participant_profile.rs`, `pension_cost_analysis.rs`. The pinned owner design declares `src/pensions/mod.rs` at line 1949.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Expose these mapped children: `actuarial_result_reference.rs`, `benefit_payment_analysis.rs`, `contribution_analysis.rs`, `demographic_projection_reference.rs`, `funded_ratio_reference.rs`, `funding_position_reference.rs`, `investment_performance_reference.rs`, `participant_profile.rs`, `pension_cost_analysis.rs`, `pension_dataset.rs`, `pension_performance.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `demographic_projection_reference.rs`, `funded_ratio_reference.rs`, `funding_position_reference.rs`, `investment_performance_reference.rs`, `participant_profile.rs`, `pension_cost_analysis.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Src Pensions interface composition
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible pensions module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. For this module, compare closure over `demographic_projection_reference.rs`, `funded_ratio_reference.rs`, `funding_position_reference.rs`, `investment_performance_reference.rs`, `participant_profile.rs`, `pension_cost_analysis.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
