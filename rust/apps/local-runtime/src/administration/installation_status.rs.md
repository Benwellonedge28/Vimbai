<!-- Local-Runtime installation status; planned design only, no implementation claimed. -->

# Ownership

This file owns the installation status contract for Local Runtime `administration`. The planned target `src/administration/installation_status.rs` appears in the pinned master at source line 1427.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Scheduling and local completion labels are not owner application. No arbitrary commands or remote workflows; use registered internal typed operations and preserve outcome uncertainty. For installation status, bind deployment profile and independent observed status, with explicit unknown and unsupported outcomes. Registration without readiness or authority never grants a safe effect.

# Integration

~~~text
approved typed internal work and owner services
   ↓
Local-Runtime installation status
   ↓
local scheduling and scoped outcomes
~~~

# Scalability

No semantic limit is imposed on eligible installation status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `WorkerUnavailable`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `service_id`, `contract_edition`, `scope_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local job finishes a review but its assigned domain effect is unresolved. Keep review complete while domain status remains unknown; do not execute a second request. Separately verify this installation status read model reports unavailable rather than making an unqualified owner result appear complete.
