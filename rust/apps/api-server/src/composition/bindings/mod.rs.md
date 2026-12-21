# Ownership

This file owns the composition / bindings module surface contract for Api Server `composition/bindings`. The planned target `src/composition/bindings/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 520.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:520](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L520).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. Expose only mapped local interfaces: `application.rs`, `automation.rs`, `database.rs`, `documents.rs`, `events.rs`, `identity.rs`, `integrations.rs`, `runtime.rs`, `security.rs`, `tenancy.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly application.rs, database.rs, identity.rs, tenancy.rs, security.rs, documents.rs, events.rs, automation.rs, runtime.rs, integrations.rs child descriptors; port descriptors preserve owner-specific availability and do not silently substitute absent required dependencies. Direct owner-local child contracts: `application.rs.md`, `automation.rs.md`, `database.rs.md`, `documents.rs.md`, `events.rs.md`, `identity.rs.md`, `integrations.rs.md`, `runtime.rs.md`, `security.rs.md`, `tenancy.rs.md`.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
composition / bindings module surface
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible composition / bindings module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A01](../../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic binding catalogue with identity port observed Unknown and security port NotRun; preserve both and keep composition unqualified, no service calls.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a01`. This is design qualification only; execution and owner acceptance remain NotRun.
