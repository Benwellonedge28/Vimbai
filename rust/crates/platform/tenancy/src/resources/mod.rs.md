<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `pagination_budget.rs`, `query_budget_binding.rs`, `resource_budget_binding.rs`, `resource_exhaustion.rs`, `tenant_resource_context.rs`, `traversal_budget_binding.rs`. The pinned owner design declares `src/resources/mod.rs` at line 1400.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `pagination_budget.rs`, `query_budget_binding.rs`, `resource_budget_binding.rs`, `resource_exhaustion.rs`, `tenant_resource_context.rs`, `traversal_budget_binding.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `pagination_budget.rs`, `query_budget_binding.rs`, `resource_budget_binding.rs`, `resource_exhaustion.rs`, `tenant_resource_context.rs`, `traversal_budget_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
current tenant scope and access decision
   ↓
Src Resources module boundary
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. In a synthetic composition fixture, import each previously qualified child (`pagination_budget.rs`, `query_budget_binding.rs`, `resource_budget_binding.rs`, `resource_exhaustion.rs`, `tenant_resource_context.rs`, `traversal_budget_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
