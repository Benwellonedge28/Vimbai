# Ownership

This file owns the transport / proxy module surface contract for Api Server `transport/proxy`. The planned target `src/transport/proxy/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 625.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:625](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L625).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `forwarded_headers.rs`, `gateway_provenance.rs`, `proxy_validation.rs`, `trusted_proxy.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly trusted_proxy.rs, forwarded_headers.rs, gateway_provenance.rs, proxy_validation.rs child descriptors; proxy metadata and owner trust observations remain independent; missing required trust evidence keeps context nonqualified. Direct owner-local child contracts: `forwarded_headers.rs.md`, `gateway_provenance.rs.md`, `proxy_validation.rs.md`, `trusted_proxy.rs.md`.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
transport / proxy module surface
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible transport / proxy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy proxy catalogue with forwarded-metadata observation Present and owner trust Unknown; retain all entries and nonqualification without handling headers.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
