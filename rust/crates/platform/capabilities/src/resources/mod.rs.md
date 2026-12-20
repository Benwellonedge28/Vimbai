<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `accelerator.rs`, `assessment.rs`, `bandwidth.rs`, `configurable_budgets.rs`, `degraded_operation.rs`, `energy.rs`, `insufficient_resources.rs`, `memory.rs`, `processing.rs`, `resource_evidence.rs`, `storage.rs`. The pinned owner design declares `src/resources/mod.rs` at line 1692.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. Expose the mapped local interfaces: `accelerator.rs`, `assessment.rs`, `bandwidth.rs`, `configurable_budgets.rs`, `degraded_operation.rs`, `energy.rs`, `insufficient_resources.rs`, `memory.rs`, `processing.rs`, `requirements.rs`, `resource_evidence.rs`, `storage.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `accelerator.rs`, `assessment.rs`, `bandwidth.rs`, `configurable_budgets.rs`, `degraded_operation.rs`, `energy.rs`, `insufficient_resources.rs`, `memory.rs`, `processing.rs`, `resource_evidence.rs`, `storage.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Src Resources module boundary
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unexpected health response formerly defaulted to full layout. Preserve legacy presentation if needed, but mark provider readiness unknown and admit no protected effect on that evidence. In a synthetic composition fixture, import each previously qualified child (`accelerator.rs`, `assessment.rs`, `bandwidth.rs`, `configurable_budgets.rs`, `degraded_operation.rs`, `energy.rs`, `insufficient_resources.rs`, `memory.rs`, `processing.rs`, `resource_evidence.rs`, `storage.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
