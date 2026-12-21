# Ownership

This file owns the composition module surface contract for Api Server `composition`. The planned target `src/composition/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 511.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:511](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L511).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. Expose only mapped local interfaces: `application_composition.rs`, `bindings/`, `capability_composition.rs`, `dependency_builder.rs`, `dependency_container.rs`, `middleware_composition.rs`, `router_composition.rs`, `validation/`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly application_composition.rs, dependency_container.rs, dependency_builder.rs, capability_composition.rs, router_composition.rs, middleware_composition.rs, bindings/mod.rs, validation/mod.rs child descriptors; composition descriptions retain independent dependency availability and overall readiness; catalogue inspection is not construction. Direct owner-local child contracts: `application_composition.rs.md`, `bindings/mod.rs.md`, `capability_composition.rs.md`, `dependency_builder.rs.md`, `dependency_container.rs.md`, `middleware_composition.rs.md`, `router_composition.rs.md`, `validation/mod.rs.md`.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
composition module surface
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible composition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A01](../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic composition catalogue with one required binding Unavailable and profile readiness Unknown. Preserve all direct entries and unqualified readiness without constructing anything.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a01`. This is design qualification only; execution and owner acceptance remain NotRun.
