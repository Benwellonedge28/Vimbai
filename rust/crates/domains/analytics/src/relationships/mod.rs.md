<!-- Src Relationships interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `association_reference.rs`, `concentration_analysis.rs`, `correlation_reference.rs`, `dependency_analysis.rs`, `network_analysis_reference.rs`, `relationship_change.rs`, `relationship_definition.rs`, `relationship_evidence.rs`, `relationship_graph_reference.rs`. The pinned owner design declares `src/relationships/mod.rs` at line 2552.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Expose these mapped children: `association_reference.rs`, `concentration_analysis.rs`, `correlation_reference.rs`, `dependency_analysis.rs`, `network_analysis_reference.rs`, `relationship_change.rs`, `relationship_definition.rs`, `relationship_evidence.rs`, `relationship_graph_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `association_reference.rs`, `concentration_analysis.rs`, `correlation_reference.rs`, `dependency_analysis.rs`, `network_analysis_reference.rs`, `relationship_change.rs`, `relationship_definition.rs`, `relationship_evidence.rs`, `relationship_graph_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Src Relationships interface composition
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible relationships module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. For this module, compare closure over `association_reference.rs`, `concentration_analysis.rs`, `correlation_reference.rs`, `dependency_analysis.rs`, `network_analysis_reference.rs`, `relationship_change.rs`, `relationship_definition.rs`, `relationship_evidence.rs`, `relationship_graph_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
