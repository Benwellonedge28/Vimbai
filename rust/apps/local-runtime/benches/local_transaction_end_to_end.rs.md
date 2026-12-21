# Ownership

This file owns the local transaction end to end contract for Local Runtime `benches`. The planned target `benches/local_transaction_end_to_end.rs` appears in the [pinned master](../LOCAL-RUNTIME-DESIGN.md) at source line 3076.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Use synthetic local transaction end to end fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Report provisional submission, owner acceptance and receipt verification independently when benchmarking.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
local transaction end to end
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible local transaction end to end work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic ten-record batch contains nine accepted and one pending; benchmark result records nine confirmed receipts without reporting the pending record committed.

Apply [L06](../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
