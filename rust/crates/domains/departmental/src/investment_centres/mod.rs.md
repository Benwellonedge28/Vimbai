<!-- Src Investment Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_assignment_reference.rs`, `capital_employed_reference.rs`, `capital_responsibility.rs`, `department_assignment.rs`, `economic_value_reference.rs`, `investment_budget_reference.rs`, `investment_centre.rs`, `investment_centre_identity.rs`, `reconciliation.rs`, `residual_income_reference.rs`, `return_on_investment_reference.rs`. The pinned owner design declares `src/investment_centres/mod.rs` at line 1064.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `asset_assignment_reference.rs`, `capital_employed_reference.rs`, `capital_responsibility.rs`, `department_assignment.rs`, `economic_value_reference.rs`, `investment_budget_reference.rs`, `investment_centre.rs`, `investment_centre_identity.rs`, `reconciliation.rs`, `residual_income_reference.rs`, `return_on_investment_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `asset_assignment_reference.rs`, `capital_employed_reference.rs`, `capital_responsibility.rs`, `department_assignment.rs`, `economic_value_reference.rs`, `investment_budget_reference.rs`, `investment_centre.rs`, `investment_centre_identity.rs`, `reconciliation.rs`, `residual_income_reference.rs`, `return_on_investment_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved asset and capital evidence
   ↓
Src Investment Centres interface composition
   ↓
invested capital responsibility views
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre, period and verified authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre, approved investment scope and qualified financial references. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Responsibility-centre evidence. A department assigned to service and profit centres has approved service for seven units and qualified recognized revenue USD 50 but no posted receipt. Show separate views without doubling revenue, no settlement or recognition inferred from internal billing approval. For this module, compare closure over `asset_assignment_reference.rs`, `capital_employed_reference.rs`, `capital_responsibility.rs`, `department_assignment.rs`, `economic_value_reference.rs`, `investment_budget_reference.rs`, `investment_centre.rs`, `investment_centre_identity.rs`, `reconciliation.rs`, `residual_income_reference.rs`, `return_on_investment_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
