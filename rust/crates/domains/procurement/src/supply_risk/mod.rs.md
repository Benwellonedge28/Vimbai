<!-- Src Supply Risk interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `alternative_supplier.rs`, `concentration_inputs.rs`, `continuity_plan.rs`, `critical_supply.rs`, `exposure_reference.rs`, `financial_risk_reference.rs`, `geopolitical_risk_reference.rs`, `lead_time_exposure.rs`, `risk_assessment_reference.rs`, `supplier_dependency.rs`, `supply_disruption.rs`. The pinned owner design declares `src/supply_risk/mod.rs` at line 1872.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Expose the mapped child interfaces: `alternative_supplier.rs`, `concentration_inputs.rs`, `continuity_plan.rs`, `critical_supply.rs`, `exposure_reference.rs`, `financial_risk_reference.rs`, `geopolitical_risk_reference.rs`, `lead_time_exposure.rs`, `risk_assessment_reference.rs`, `supplier_dependency.rs`, `supply_disruption.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `alternative_supplier.rs`, `concentration_inputs.rs`, `continuity_plan.rs`, `critical_supply.rs`, `exposure_reference.rs`, `financial_risk_reference.rs`, `geopolitical_risk_reference.rs`, `lead_time_exposure.rs`, `risk_assessment_reference.rs`, `supplier_dependency.rs`, `supply_disruption.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Src Supply Risk interface composition
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible supply risk module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. For this module, compare closure over `alternative_supplier.rs`, `concentration_inputs.rs`, `continuity_plan.rs`, `critical_supply.rs`, `exposure_reference.rs`, `financial_risk_reference.rs`, `geopolitical_risk_reference.rs`, `lead_time_exposure.rs`, `risk_assessment_reference.rs`, `supplier_dependency.rs`, `supply_disruption.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
