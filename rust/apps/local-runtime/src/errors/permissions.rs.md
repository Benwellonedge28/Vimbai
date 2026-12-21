# Ownership

This file owns the permissions contract for Local Runtime `errors`. The planned target `src/errors/permissions.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1756.

Exact repository placement verified against [pinned master](../../LOCAL-RUNTIME-DESIGN.md) line 1756 for `rust/apps/local-runtime/src/errors/permissions.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. For permissions, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

Reconciliation rule: Preserve the owner-supplied permission-related error identity and installation context separately; inability to obtain an observation is not a negative permission result and does not determine shutdown coverage.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
permissions
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible permissions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic shutdown report rows have error category PermissionRelated but one reports checkpoint reached and the other checkpoint Unknown; the error presentation retains both checkpoint statuses without changing permissions or stopping a process.

Case trace: [l06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06).

Apply [L06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
