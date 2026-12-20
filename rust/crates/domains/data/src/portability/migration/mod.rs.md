<!-- Src Portability Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `assessment.rs`, `cutover.rs`, `dry_run.rs`, `mapping.rs`, `plan.rs`, `reconciliation.rs`. The pinned owner design declares `src/portability/migration/mod.rs` at line 601.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. Expose the mapped local interfaces: `assessment.rs`, `cutover.rs`, `dry_run.rs`, `mapping.rs`, `plan.rs`, `reconciliation.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `assessment.rs`, `cutover.rs`, `dry_run.rs`, `mapping.rs`, `plan.rs`, `reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Src Portability Migration module boundary
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible portability / migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. In a synthetic composition fixture, import each previously qualified child (`assessment.rs`, `cutover.rs`, `dry_run.rs`, `mapping.rs`, `plan.rs`, `reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
