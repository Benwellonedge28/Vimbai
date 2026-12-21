# Ownership

This file owns the authorization requirement contract for Api Server `routing/metadata`. The planned target `src/routing/metadata/authorization_requirement.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 662.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 662; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. For authorization requirement, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority.

Reconciliation rule: Route catalogue authorization-requirement metadata describes an owner-supplied requirement, not an evaluated grant or business result.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
authorization requirement
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible authorization requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given two inert route descriptors, one has a requirement label and no decision; catalogue returns label and decision absent.

Apply [A01](../../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
