# Ownership

This file owns the errors module surface contract for Local Runtime `errors`. The planned target `src/errors/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1751.

Exact repository placement verified against [pinned master](../../LOCAL-RUNTIME-DESIGN.md) line 1751 for `rust/apps/local-runtime/src/errors/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Expose the mapped local interfaces: `compatibility.rs`, `configuration.rs`, `dependency.rs`, `hosting.rs`, `installation.rs`, `mapping.rs`, `permissions.rs`, `platform.rs`, `presentation.rs`, `recovery.rs`, `shutdown.rs`, `startup.rs`, `upgrade.rs`. Loading a module does not activate permissions or change durable state.

Reconciliation rule: Expose precisely the 13 direct error descriptors: configuration, startup, installation, hosting, permissions, platform, compatibility, dependency, recovery, upgrade, shutdown, mapping and presentation; no descriptor implies execution of a recovery or shutdown.

Exact direct planned child contracts: `compatibility.rs.md`, `configuration.rs.md`, `dependency.rs.md`, `hosting.rs.md`, `installation.rs.md`, `mapping.rs.md`, `permissions.rs.md`, `platform.rs.md`, `presentation.rs.md`, `recovery.rs.md`, `shutdown.rs.md`, `startup.rs.md`, `upgrade.rs.md`.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
errors module surface
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible errors module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): From 13 synthetic catalogue descriptors with shutdown coverage Unknown and installation outcome separately NotRun, catalogue readback retains independent error categories and statuses; no process or installation is changed.

Case trace: [l06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06).

Apply [L06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
