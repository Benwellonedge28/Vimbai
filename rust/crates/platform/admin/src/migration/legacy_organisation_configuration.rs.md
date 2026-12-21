<!-- Migration / legacy organisation configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy organisation configuration contract for Admin `migration`. The planned target `src/migration/legacy_organisation_configuration.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2695.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For legacy organisation configuration, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Migration / legacy organisation configuration
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible legacy organisation configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/legacy_organisation_configuration.rs, use an isolated fixture for this contract: For legacy organisation configuration, pin exact intended scope, payload and effective edition. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
