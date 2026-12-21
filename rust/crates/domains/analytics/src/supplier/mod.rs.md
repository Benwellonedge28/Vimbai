<!-- Src Supplier interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `procurement_efficiency.rs`, `supplier_concentration.rs`, `supplier_dataset.rs`, `supplier_delivery_performance.rs`, `supplier_dependency.rs`, `supplier_expenditure.rs`, `supplier_payment_analysis.rs`, `supplier_profile.rs`, `supplier_quality.rs`, `supplier_risk_reference.rs`. The pinned owner design declares `src/supplier/mod.rs` at line 2208.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify denominator, source, time basis and scope for the named metric. Respect sector evidence and approved disclosure; role eligibility and data access are distinct. Missing sector data is not measured zero, and recommendations are not a legal or accounting determination. Expose these mapped children: `procurement_efficiency.rs`, `supplier_concentration.rs`, `supplier_dataset.rs`, `supplier_delivery_performance.rs`, `supplier_dependency.rs`, `supplier_expenditure.rs`, `supplier_payment_analysis.rs`, `supplier_profile.rs`, `supplier_quality.rs`, `supplier_risk_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `procurement_efficiency.rs`, `supplier_concentration.rs`, `supplier_dataset.rs`, `supplier_delivery_performance.rs`, `supplier_dependency.rs`, `supplier_expenditure.rs`, `supplier_payment_analysis.rs`, `supplier_profile.rs`, `supplier_quality.rs`, `supplier_risk_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified operational or sector evidence
   ↓
Src Supplier interface composition
   ↓
scoped measurements and reviewers
~~~

# Scalability

No semantic limit is imposed on eligible supplier module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceUnavailable`, `PopulationMismatch`, `ScopeRestricted`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectRef`, `PopulationRef`, `MetricEdition`, `Unit`, `Period`, `SourceEvidence`, `DisclosureStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Two time periods use different eligible cohorts; do not publish a growth comparison until comparable cohorts are defined. A missing meter reading is unresolved even when other sites report zero. For this module, compare closure over `procurement_efficiency.rs`, `supplier_concentration.rs`, `supplier_dataset.rs`, `supplier_delivery_performance.rs`, `supplier_dependency.rs`, `supplier_expenditure.rs`, `supplier_payment_analysis.rs`, `supplier_profile.rs`, `supplier_quality.rs`, `supplier_risk_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
