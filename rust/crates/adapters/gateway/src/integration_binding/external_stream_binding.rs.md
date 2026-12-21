# Ownership

This file owns the external stream binding contract for Gateway `integration_binding`. The planned target `src/integration_binding/external_stream_binding.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2327.

Exact planned location: [pinned master](../../RUST-GATEWAY-DESIGN.md) line 2327; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For external stream binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

Reconciliation rule: Historical stream metadata records observed parts and explicit completeness; response observation cannot prove complete owner effect.

# Integration

```text
approved typed owner request and audience policy
   ↓
external stream binding
   ↓
scoped recipient and qualified domain service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible external stream binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A supplied stream record has two parts and declared third missing; report incomplete and no owner-effect conclusion.

Apply [G05](../../GATEWAY-ACCEPTANCE-174.md#g05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
