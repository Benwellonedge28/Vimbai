# Ownership

This file owns the device scope binding contract for Api Server `synchronization`. The planned target `src/synchronization/device_scope_binding.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3923.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3923](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3923).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. For device scope binding, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority.

**File-specific invariant:** A sync descriptor preserves supplied device scope label and evidence edition separate from current authority observation; stale/missing evidence prevents qualifying protected application.

# Integration

```text
authorized peer, document and delivery projection
   ↓
device scope binding
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible device scope binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../API-SERVER-ACCEPTANCE-175.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic device descriptor scope S1, evidence revision R1 and current observation Unknown yields nonqualified application rather than posted status; no device interaction or actual access decision.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
