<!-- Compatibility / legacy health responses; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy health responses contract for Admin `compatibility`. The planned target `src/compatibility/legacy_health_responses.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2722.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For legacy health responses, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Compatibility / legacy health responses
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible legacy health responses work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/compatibility/legacy_health_responses.rs, use an isolated fixture for this contract: For legacy health responses, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
