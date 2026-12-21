<!-- Src Intelligence Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `intelligence_evidence.rs`, `intelligence_result_reference.rs`. The pinned owner design declares `src/intelligence_integration/mod.rs` at line 2665.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Recommendations and signals remain inert; no execution capability, arbitrary remote action, or autonomous live changes. A target, observed value, missed data and independently accepted action remain distinguishable. Expose these mapped children: `analytical_anomaly.rs`, `analytical_explanation.rs`, `analytical_fact.rs`, `analytical_finding.rs`, `analytical_pattern.rs`, `analytical_recommendation.rs`, `analytical_signal.rs`, `intelligence_evidence.rs`, `intelligence_request.rs`, `intelligence_result_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `intelligence_evidence.rs`, `intelligence_result_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified metric results and approved decision constraints
   ↓
Src Intelligence Integration interface composition
   ↓
independent authorized decision owners
~~~

# Scalability

No semantic limit is imposed on eligible intelligence integration module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ConstraintUnknown`, `InsufficientEvidence`, `StaleResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `DecisionId`, `ResultSnapshot`, `AssumptionSet`, `ConstraintRef`, `RecommendationStatus`, `EvidenceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A cost-reduction recommendation has a projected USD 20 benefit and USD 5 estimated cost; only show assumptions and options. It cannot post, send, approve or move funds. For this module, compare closure over `intelligence_evidence.rs`, `intelligence_result_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
