<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation_recovery.rs`, `backup_reference.rs`, `package_recovery.rs`, `recovery_plan.rs`, `registry_reconstruction.rs`, `release_recovery.rs`, `restore_contract.rs`, `snapshot_reconstruction.rs`, `verification.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 1742.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. Expose the mapped local interfaces: `activation_recovery.rs`, `backup_reference.rs`, `package_recovery.rs`, `recovery_plan.rs`, `registry_reconstruction.rs`, `release_recovery.rs`, `restore_contract.rs`, `snapshot_reconstruction.rs`, `verification.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `activation_recovery.rs`, `backup_reference.rs`, `package_recovery.rs`, `recovery_plan.rs`, `registry_reconstruction.rs`, `release_recovery.rs`, `restore_contract.rs`, `snapshot_reconstruction.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Src Recovery interface composition
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two editions have the right counts but an alias changed owner. Block cutover; resolve a lost activation receipt through original operation lookup. For this module, compare closure over `activation_recovery.rs`, `backup_reference.rs`, `package_recovery.rs`, `recovery_plan.rs`, `registry_reconstruction.rs`, `release_recovery.rs`, `restore_contract.rs`, `snapshot_reconstruction.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
