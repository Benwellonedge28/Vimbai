# Ownership

This file owns the subscription request contract for Api Server `subscriptions`. The planned target `src/subscriptions/subscription_request.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3663.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3663](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3663).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. For subscription request, validate the applicable subscriptions interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

**File-specific invariant:** A subscription request description records original request identity, requested version and owner outcome independently. A request descriptor is not a created subscription.

# Integration

```text
authorized peer, document and delivery projection
   ↓
subscription request
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible subscription request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Compare inert request records S1 supplied Pending and S2 Unknown, both owner outcome NotRun. Preserve original IDs and independent dispositions without subscribing.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
