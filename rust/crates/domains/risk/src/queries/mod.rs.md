<!-- Src Queries interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment_query.rs`, `exposure_query.rs`, `filters.rs`, `historical_query.rs`, `indicator_query.rs`, `pagination.rs`, `risk_query.rs`, `scenario_query.rs`, `treatment_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 1019.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. Expose the mapped local interfaces: `assessment_query.rs`, `exposure_query.rs`, `filters.rs`, `historical_query.rs`, `indicator_query.rs`, `pagination.rs`, `risk_query.rs`, `scenario_query.rs`, `treatment_query.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `assessment_query.rs`, `exposure_query.rs`, `filters.rs`, `historical_query.rs`, `indicator_query.rs`, `pagination.rs`, `risk_query.rs`, `scenario_query.rs`, `treatment_query.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed risk classification and scoped evidence
   ↓
Src Queries interface composition
   ↓
authorized read and reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved risk report is revoked for a recipient before handoff; no title or payload leaks, and approval remains historically recorded. For this module, compare closure over `assessment_query.rs`, `exposure_query.rs`, `filters.rs`, `historical_query.rs`, `indicator_query.rs`, `pagination.rs`, `risk_query.rs`, `scenario_query.rs`, `treatment_query.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
