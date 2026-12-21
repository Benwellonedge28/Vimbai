<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `association_reconciliation.rs`, `inconsistent_boundary.rs`, `orphaned_organisation.rs`, `ownership_reconciliation.rs`, `recovery_checkpoint.rs`, `recovery_plan_binding.rs`, `recovery_verification.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 1279.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. Expose only these mapped local interfaces: `association_reconciliation.rs`, `incomplete_provisioning.rs`, `inconsistent_boundary.rs`, `orphaned_membership.rs`, `orphaned_organisation.rs`, `ownership_reconciliation.rs`, `recovery_checkpoint.rs`, `recovery_plan_binding.rs`, `recovery_verification.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `association_reconciliation.rs`, `inconsistent_boundary.rs`, `orphaned_organisation.rs`, `ownership_reconciliation.rs`, `recovery_checkpoint.rs`, `recovery_plan_binding.rs`, `recovery_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Src Recovery interface composition
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree. For this module, compare closure over `association_reconciliation.rs`, `inconsistent_boundary.rs`, `orphaned_organisation.rs`, `ownership_reconciliation.rs`, `recovery_checkpoint.rs`, `recovery_plan_binding.rs`, `recovery_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
