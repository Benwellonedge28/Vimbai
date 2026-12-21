# Ownership

This file owns the integration binding module surface contract for Local Runtime `integration_binding`. The planned target `src/integration_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1373.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1373](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1373).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Scheduling and local completion labels are not owner application. No arbitrary commands or remote workflows; use registered internal typed operations and preserve outcome uncertainty. Expose the mapped local interfaces: `configuration.rs`, `connectivity_binding.rs`, `credential_reference.rs`, `deferred_operation_binding.rs`, `outbound_execution_binding.rs`, `provider_availability.rs`, `status.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Integration facade composes credential-reference and outbound outcome observations without performing external effects or granting credentials. Direct owner-local child contracts: `configuration.rs.md`, `connectivity_binding.rs.md`, `credential_reference.rs.md`, `deferred_operation_binding.rs.md`, `outbound_execution_binding.rs.md`, `provider_availability.rs.md`, `status.rs.md`.

# Integration

```text
approved typed internal work and owner services
   ↓
integration binding module surface
   ↓
local scheduling and scoped outcomes
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `WorkerUnavailable`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `service_id`, `contract_edition`, `scope_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L04](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy integration has review complete but no qualified provider outcome. Expected unresolved, no execution.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l04`. This is design qualification only; execution and owner acceptance remain NotRun.
