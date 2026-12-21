# Ownership

This file owns the in process dispatch contract for Gateway `transports/local`. The planned target `src/transports/local/in_process_dispatch.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1394.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1394](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1394).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For in process dispatch, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

**File-specific invariant:** A local dispatch observation preserves original operation identity and supplied result separately from owner application status. In-process category is not proof of completion.

# Integration

```text
typed authorized request and registered response schema
   ↓
in process dispatch
   ↓
approved consumer and owner handlers
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible in process dispatch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G03](../../../GATEWAY-ACCEPTANCE-174.md#g03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy operation O1 has dispatch observation Complete and owner result Unknown; retain both without invoking local code or creating effects.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g03`. This is design qualification only; execution and owner acceptance remain NotRun.
