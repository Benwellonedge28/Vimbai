# Ownership

This file owns the organisation closed contract for Tenancy `events`. The planned target `src/events/organisation_closed.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1324.

Exact planned placement: [pinned master](../../TENANCY-DESIGN.md) at source line 1324; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Events expose exact committed lifecycle facts only to eligible consumers; transport receipt and diagnostic visibility confer no access grants. For organisation closed, bind the events record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Closure observation records exact organisation ID and effective edition without deleting prior membership or financial history.

# Integration

```text
committed tenant changes and sanitized fixture metadata
   ↓
organisation closed
   ↓
scoped observability and verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible organisation closed work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ScopeDenied`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `event_id`, `source_revision`, `access_ref`, `receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture O1 close evidence exists; show O1 closed while previously recorded office archive references stay intact and no new access decision is inferred.

Apply [T05](../../TENANCY-ACCEPTANCE-167.md#t05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
