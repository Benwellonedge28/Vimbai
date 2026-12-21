# Ownership

This file owns the retry guidance contract for Api Server `admission/overload`. The planned target `src/admission/overload/retry_guidance.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 3766.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. For retry guidance, retain original operation, scoped revision and durable resume checkpoint. A timeout is outcome-unknown until the owner resolves it.

Retry guidance is advisory, scoped to the original request, and not permission to reapply an unknown owner effect. A transient overload response carries no owner receipt.

# Integration

```text
verified caller context and owning policy decisions
   ↓
retry guidance
   ↓
scoped handler admission and protected projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible retry guidance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Return an approved retry window for a queued synthetic read; supply an already dispatched unknown write and preserve its original lookup identity rather than instructing resubmission.

Shared acceptance context: Apply [A02](../../../API-SERVER-ACCEPTANCE-175.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
