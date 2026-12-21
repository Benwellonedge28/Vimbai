# Ownership

This file owns the tests / support module surface verification fixture for Local Runtime `tests/support`. The planned target `tests/support/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 2902.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Expose the mapped local interfaces: `application_process.rs`, `assertions.rs`, `failure_injection.rs`, `local_client.rs`, `platform_environment.rs`, `temporary_installation.rs`, `test_configuration.rs`. Loading a module does not activate permissions or change durable state.

Fixture support facade keeps explicitly supplied process status and checkpoint observations separate.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
tests / support module surface
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible tests / support module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic source record started with no checkpoint evidence; output records started and checkpoint unknown, not pass.

Apply [L06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
