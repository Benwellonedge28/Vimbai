# Ownership

This file owns the lib contract for Local Runtime `src`. Planned Rust target `src/lib.rs`. See pinned [design](../LOCAL-RUNTIME-DESIGN.md) at source line 372. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:467](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L467).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose CLI/app adapters over Runtime and existing gateway handlers, not a second engine. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Local Runtime crate facade exposes composition/readiness and independent owner status only; historical local state cannot confer current authority or replace domain services. Direct owner-local child contracts: `administration/mod.rs.md`, `api_binding/mod.rs.md`, `application_binding/mod.rs.md`, `automation_binding/mod.rs.md`, `backup_binding/mod.rs.md`, `book_binding/mod.rs.md`, `bootstrap/mod.rs.md`, `capabilities/mod.rs.md`, `cli/mod.rs.md`, `compatibility/mod.rs.md`, `composition/mod.rs.md`, `configuration/mod.rs.md`, `device/mod.rs.md`, `diagnostics/mod.rs.md`, `directories/mod.rs.md`, `documents_binding/mod.rs.md`, `environment/mod.rs.md`, `errors/mod.rs.md`, `events_binding/mod.rs.md`, `federation_binding/mod.rs.md`, `first_run/mod.rs.md`, `foundation/mod.rs.md`, `gateway_binding/mod.rs.md`, `health/mod.rs.md`, `hosting/mod.rs.md`, `identity_binding/mod.rs.md`, `installation/mod.rs.md`, `instance/mod.rs.md`, `integration_binding/mod.rs.md`, `lifecycle/mod.rs.md`, `local_access/mod.rs.md`, `main.rs.md`, `multimodal_binding/mod.rs.md`, `networking/mod.rs.md`, `notifications_binding/mod.rs.md`, `observability/mod.rs.md`, `offline_operation/mod.rs.md`, `platform/mod.rs.md`, `portability/mod.rs.md`, `power/mod.rs.md`, `privacy/mod.rs.md`, `profiles/mod.rs.md`, `recovery/mod.rs.md`, `resource_binding/mod.rs.md`, `restoration_binding/mod.rs.md`, `runtime_binding/mod.rs.md`, `security_binding/mod.rs.md`, `storage_binding/mod.rs.md`, `synchronisation_binding/mod.rs.md`, `tenancy_binding/mod.rs.md`, `upgrades/mod.rs.md`, `worker_binding/mod.rs.md`.

# Integration

```text
Approved local application inputs
   ↓
lib
   ↓
Scoped Local Runtime application
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible src work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by registered CLI schema, approved local profile/config revision and stable instance ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Accept only approved structured commands and paths; no arbitrary process execution or production effect in fixture.

# Errors

Use typed InvalidArguments / UnsupportedCapability / OperationBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `instance_ref`, `profile_rev`, `scope`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-L](../../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l) (NotRun). Reproduce existing CLI behavior and show requested, unavailable and verified actions separately. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Toy local runtime has staged Book data but current owner store unavailable. Report staged/unready, no new Book or owner effect.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l`. This is design qualification only; execution and owner acceptance remain NotRun.
