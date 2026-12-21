<!-- Src Insurance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `claims_frequency_reference.rs`, `claims_severity_reference.rs`, `combined_ratio_reference.rs`, `expense_ratio_reference.rs`, `insurance_profile.rs`, `loss_ratio_reference.rs`, `reserve_adequacy_reference.rs`, `retention_analysis.rs`. The pinned owner design declares `src/insurance/mod.rs` at line 1923.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Expose these mapped children: `claims_analysis.rs`, `claims_frequency_reference.rs`, `claims_severity_reference.rs`, `combined_ratio_reference.rs`, `expense_ratio_reference.rs`, `insurance_dataset.rs`, `insurance_profile.rs`, `loss_ratio_reference.rs`, `premium_analysis.rs`, `reinsurance_performance.rs`, `reserve_adequacy_reference.rs`, `retention_analysis.rs`, `underwriting_performance.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `claims_frequency_reference.rs`, `claims_severity_reference.rs`, `combined_ratio_reference.rs`, `expense_ratio_reference.rs`, `insurance_profile.rs`, `loss_ratio_reference.rs`, `reserve_adequacy_reference.rs`, `retention_analysis.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Src Insurance interface composition
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible insurance module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. For this module, compare closure over `claims_frequency_reference.rs`, `claims_severity_reference.rs`, `combined_ratio_reference.rs`, `expense_ratio_reference.rs`, `insurance_profile.rs`, `loss_ratio_reference.rs`, `reserve_adequacy_reference.rs`, `retention_analysis.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
