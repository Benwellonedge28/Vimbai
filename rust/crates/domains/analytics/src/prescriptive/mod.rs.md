<!-- Src Prescriptive interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `decision_evidence.rs`, `expected_outcome.rs`, `optimisation_result_reference.rs`, `uncertainty_assessment.rs`. The pinned owner design declares `src/prescriptive/mod.rs` at line 1052.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Recommendations and signals remain inert; no execution capability, arbitrary remote action, or autonomous live changes. A target, observed value, missed data and independently accepted action remain distinguishable. Expose these mapped children: `decision_alternative.rs`, `decision_constraint.rs`, `decision_context.rs`, `decision_evaluation.rs`, `decision_evidence.rs`, `decision_objective.rs`, `decision_tradeoff.rs`, `expected_outcome.rs`, `feasible_alternative.rs`, `infeasible_alternative.rs`, `optimisation_request.rs`, `optimisation_result_reference.rs`, `recommendation.rs`, `uncertainty_assessment.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `decision_evidence.rs`, `expected_outcome.rs`, `optimisation_result_reference.rs`, `uncertainty_assessment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified metric results and approved decision constraints
   ↓
Src Prescriptive interface composition
   ↓
independent authorized decision owners
~~~

# Scalability

No semantic limit is imposed on eligible prescriptive module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ConstraintUnknown`, `InsufficientEvidence`, `StaleResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `DecisionId`, `ResultSnapshot`, `AssumptionSet`, `ConstraintRef`, `RecommendationStatus`, `EvidenceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A cost-reduction recommendation has a projected USD 20 benefit and USD 5 estimated cost; only show assumptions and options. It cannot post, send, approve or move funds. For this module, compare closure over `decision_evidence.rs`, `expected_outcome.rs`, `optimisation_result_reference.rs`, `uncertainty_assessment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
