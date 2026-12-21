<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `cancellation_contract.rs`, `checkpoint_contract.rs`, `eviction_workload.rs`, `expiration_workload.rs`, `invalidation_workload.rs`, `loading_workload.rs`, `maintenance_workload.rs`, `recovery_workload.rs`, `refresh_workload.rs`, `runtime_binding.rs`, `warming_workload.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2809.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. Expose the mapped local interfaces: `cancellation_contract.rs`, `checkpoint_contract.rs`, `eviction_workload.rs`, `expiration_workload.rs`, `invalidation_workload.rs`, `loading_workload.rs`, `maintenance_workload.rs`, `recovery_workload.rs`, `refresh_workload.rs`, `resource_requirements.rs`, `runtime_binding.rs`, `warming_workload.rs`, `workload_descriptor.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `cancellation_contract.rs`, `checkpoint_contract.rs`, `eviction_workload.rs`, `expiration_workload.rs`, `invalidation_workload.rs`, `loading_workload.rs`, `maintenance_workload.rs`, `recovery_workload.rs`, `refresh_workload.rs`, `runtime_binding.rs`, `warming_workload.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Src Workloads module boundary
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A 600-item tenant workload hits its configured budget; another tenant can still load. Evicted values remain available at their source, and duplicate lookup does not duplicate refresh work. In a synthetic composition fixture, import each previously qualified child (`cancellation_contract.rs`, `checkpoint_contract.rs`, `eviction_workload.rs`, `expiration_workload.rs`, `invalidation_workload.rs`, `loading_workload.rs`, `maintenance_workload.rs`, `recovery_workload.rs`, `refresh_workload.rs`, `runtime_binding.rs`, `warming_workload.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
