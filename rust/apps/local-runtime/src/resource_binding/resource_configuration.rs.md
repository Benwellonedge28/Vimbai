# Ownership

This file owns the resource configuration contract for Local Runtime `resource_binding`. The planned target `src/resource_binding/resource_configuration.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1575.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. For resource configuration, carry resource binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Resource configuration records requested budget separately from measured consumption.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
resource configuration
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible resource configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Configured budget 100 and measured use 60 leave available measurement 40; requested budget does not become observed use.

Apply [L06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
