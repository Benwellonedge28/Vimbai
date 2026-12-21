# Ownership

This file owns the compatibility module surface contract for Api Server `compatibility`. The planned target `src/compatibility/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 4198.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. Expose only mapped local interfaces: `compatibility_verification.rs`, `legacy_calculators.rs`, `legacy_graphql.rs`, `legacy_headers.rs`, `legacy_identity.rs`, `legacy_pagination.rs`, `legacy_payloads.rs`, `legacy_responses.rs`, `legacy_router.rs`, `legacy_routes.rs`, `legacy_service_prefixes.rs`, `legacy_websocket.rs`. Imports perform no work and confer no authority.

Group legacy mappings by named route and edition without duplicating business responses; a compatible shape cannot imply current capability or authority.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
compatibility module surface
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read a mocked legacy report via its supported alias and compare expected shape. Disable its backing service and require explicit unsupported rather than serving fabricated legacy payloads.

Shared acceptance context: Apply [A01](../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
