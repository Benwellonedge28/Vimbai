<!-- Src Recommendations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `expected_cost.rs`, `recommendation_evidence.rs`, `recommendation_outcome.rs`, `recommendation_review.rs`. The pinned owner design declares `src/recommendations/mod.rs` at line 2641.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Recommendations and signals remain inert; no execution capability, arbitrary remote action, or autonomous live changes. A target, observed value, missed data and independently accepted action remain distinguishable. Expose these mapped children: `expected_benefit.rs`, `expected_cost.rs`, `recommendation.rs`, `recommendation_alternative.rs`, `recommendation_context.rs`, `recommendation_evidence.rs`, `recommendation_limitation.rs`, `recommendation_methodology.rs`, `recommendation_outcome.rs`, `recommendation_priority.rs`, `recommendation_review.rs`, `recommendation_rule.rs`, `recommendation_uncertainty.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `expected_cost.rs`, `recommendation_evidence.rs`, `recommendation_outcome.rs`, `recommendation_review.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified metric results and approved decision constraints
   ↓
Src Recommendations interface composition
   ↓
independent authorized decision owners
~~~

# Scalability

No semantic limit is imposed on eligible recommendations module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ConstraintUnknown`, `InsufficientEvidence`, `StaleResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `DecisionId`, `ResultSnapshot`, `AssumptionSet`, `ConstraintRef`, `RecommendationStatus`, `EvidenceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A cost-reduction recommendation has a projected USD 20 benefit and USD 5 estimated cost; only show assumptions and options. It cannot post, send, approve or move funds. For this module, compare closure over `expected_cost.rs`, `recommendation_evidence.rs`, `recommendation_outcome.rs`, `recommendation_review.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
