# Ownership

This file owns the endpoints / identity / passwords module surface contract for Api Server `endpoints/identity/passwords`. The planned target `src/endpoints/identity/passwords/mod.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at source line 1166.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:1166](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L1166).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `change_password.rs`, `complete_reset.rs`, `request_reset.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly change_password.rs, request_reset.rs, complete_reset.rs child descriptors; credential-change and reset outcome descriptors record original refs and supplied owner status without raw credential or recovery material; no catalogue performs credential changes. Direct owner-local child contracts: `change_password.rs.md`, `complete_reset.rs.md`, `request_reset.rs.md`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / identity / passwords module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / identity / passwords module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy password catalogue with reset request Accepted and owner completion Unknown, preserve all entries and nonqualified completion, no credential actions.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
