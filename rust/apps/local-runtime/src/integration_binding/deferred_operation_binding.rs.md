<!-- Local-Runtime deferred operation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the deferred operation binding contract for Local Runtime `integration_binding`. The planned target `src/integration_binding/deferred_operation_binding.rs` appears in the pinned master at source line 1379.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Scheduling and local completion labels are not owner application. No arbitrary commands or remote workflows; use registered internal typed operations and preserve outcome uncertainty. For deferred operation binding, carry integration binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
approved typed internal work and owner services
   ↓
Local-Runtime deferred operation binding
   ↓
local scheduling and scoped outcomes
~~~

# Scalability

No semantic limit is imposed on eligible deferred operation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `WorkerUnavailable`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `service_id`, `contract_edition`, `scope_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local job finishes a review but its assigned domain effect is unresolved. Keep review complete while domain status remains unknown; do not execute a second request. Separately verify this deferred operation binding read model reports unavailable rather than making an unqualified owner result appear complete.
