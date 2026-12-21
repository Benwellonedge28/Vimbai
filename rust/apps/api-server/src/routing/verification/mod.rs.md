# Ownership

This file owns the routing / verification module surface contract for Api Server `routing/verification`. The planned target `src/routing/verification/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 677.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 677; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. Expose only mapped local interfaces: `ambiguous_route_detection.rs`, `duplicate_route_detection.rs`, `gateway_parity.rs`, `route_coverage.rs`, `security_metadata_coverage.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Route verification facade keeps catalogue coverage, ambiguity and parity observation grades distinct from operation results. Direct child contracts: `ambiguous_route_detection.rs`, `duplicate_route_detection.rs`, `gateway_parity.rs`, `route_coverage.rs`, `security_metadata_coverage.rs`.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
routing / verification module surface
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible routing / verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic parity mismatch and one ambiguous descriptor remain separately reported; no endpoint called or receipt generated.

Apply [A01](../../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
