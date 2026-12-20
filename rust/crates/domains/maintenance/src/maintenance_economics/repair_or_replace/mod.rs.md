<!-- Src Maintenance Economics Repair Or Replace interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_flow_reference.rs`, `comparison_reference.rs`, `remaining_life_reference.rs`, `repair_scenario.rs`, `replacement_scenario.rs`, `residual_value_reference.rs`, `risk_reference.rs`. The pinned owner design declares `src/maintenance_economics/repair_or_replace/mod.rs` at line 2168.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `cash_flow_reference.rs`, `comparison_reference.rs`, `remaining_life_reference.rs`, `repair_scenario.rs`, `replacement_scenario.rs`, `residual_value_reference.rs`, `risk_reference.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `cash_flow_reference.rs`, `comparison_reference.rs`, `remaining_life_reference.rs`, `repair_scenario.rs`, `replacement_scenario.rs`, `residual_value_reference.rs`, `risk_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Costing, Budgeting, Finance or Assets evidence
   ↓
Src Maintenance Economics Repair Or Replace interface composition
   ↓
maintenance cost projection reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by scenario revision, currency, period and source evidence ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying work and scenario revisions, exact Common money/currency, basis period and owner-result reference. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Estimate, actual and aggregate. Given USD 120 projected, a USD 60 approved charge, a cost line receipt and no qualified refreshed job total, show estimate and line separately and aggregate outcome unresolved. For a USD 100 budget line with no actuals coverage, do not display USD 100 available or spend of zero. Internally different currencies require separate buckets or explicit owner conversion evidence. For this module, compare closure over `cash_flow_reference.rs`, `comparison_reference.rs`, `remaining_life_reference.rs`, `repair_scenario.rs`, `replacement_scenario.rs`, `residual_value_reference.rs`, `risk_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
