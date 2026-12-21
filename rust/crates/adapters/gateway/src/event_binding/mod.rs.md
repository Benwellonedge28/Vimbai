# Ownership

This file owns the event binding module surface contract for Gateway `event_binding`. The planned target `src/event_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2276.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:2276](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L2276).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. Expose only the mapped local interfaces: `event_cursor_binding.rs`, `event_disclosure_binding.rs`, `event_operation_binding.rs`, `event_resume_binding.rs`, `event_stream_binding.rs`, `event_transport_verification.rs`, `subscription_authority_binding.rs`, `subscription_context.rs`, `subscription_request_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose event_operation_binding, event_stream_binding, subscription_request_binding, subscription_authority_binding, subscription_context, event_cursor_binding, event_resume_binding, event_disclosure_binding and event_transport_verification descriptors. Gateway catalogue is not an event broker. Direct owner-local child contracts: `event_cursor_binding.rs.md`, `event_disclosure_binding.rs.md`, `event_operation_binding.rs.md`, `event_resume_binding.rs.md`, `event_stream_binding.rs.md`, `event_transport_verification.rs.md`, `subscription_authority_binding.rs.md`, `subscription_context.rs.md`, `subscription_request_binding.rs.md`.

# Integration

```text
approved typed owner request and audience policy
   ↓
event binding module surface
   ↓
scoped recipient and qualified domain service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible event binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G05](../../GATEWAY-ACCEPTANCE-174.md#g05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect nine inert descriptors with supplied subscription request stage Pending and consumer application Unknown. Retain nine entries and both statuses without subscribing, resuming or disclosing events.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g05`. This is design qualification only; execution and owner acceptance remain NotRun.
