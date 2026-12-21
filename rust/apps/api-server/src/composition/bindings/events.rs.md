# Ownership

This file owns the events contract for Api Server `composition/bindings`. The planned target `src/composition/bindings/events.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 527.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. For events, validate the applicable composition / bindings interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Bind the typed event stream and owner scope without claiming that registered streams are consumed or handlers ran.

# Integration

```text
validated runtime profile and registered route manifest
   ↓
events
   ↓
API startup and health presentation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible events work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): With configured event owner and zero verified deliveries, report bound subscription and no accepted delivery; do not mark the related admin update complete.

Shared acceptance context: Apply [A01](../../../API-SERVER-ACCEPTANCE-175.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
