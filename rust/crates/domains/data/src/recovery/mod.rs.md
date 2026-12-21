<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment.rs`, `checkpoint_recovery.rs`, `corruption_recovery.rs`, `disaster_recovery.rs`, `interruption.rs`, `objectives.rs`, `recovery_drill.rs`, `recovery_plan.rs`, `verification.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 568.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. Expose the mapped local interfaces: `assessment.rs`, `checkpoint_recovery.rs`, `corruption_recovery.rs`, `disaster_recovery.rs`, `interruption.rs`, `objectives.rs`, `recovery_drill.rs`, `recovery_plan.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `assessment.rs`, `checkpoint_recovery.rs`, `corruption_recovery.rs`, `disaster_recovery.rs`, `interruption.rs`, `objectives.rs`, `recovery_drill.rs`, `recovery_plan.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Src Recovery interface composition
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. For this module, compare closure over `assessment.rs`, `checkpoint_recovery.rs`, `corruption_recovery.rs`, `disaster_recovery.rs`, `interruption.rs`, `objectives.rs`, `recovery_drill.rs`, `recovery_plan.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
