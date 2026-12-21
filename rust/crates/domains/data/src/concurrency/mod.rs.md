<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `conflict.rs`, `consistency.rs`, `fencing.rs`, `idempotency.rs`, `publication_guard.rs`, `revision.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 610.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. Expose the mapped local interfaces: `conflict.rs`, `consistency.rs`, `fencing.rs`, `idempotency.rs`, `publication_guard.rs`, `revision.rs`. Loading a module does not activate permissions or change durable state. Keep the previously verified interfaces `conflict.rs`, `consistency.rs`, `fencing.rs`, `idempotency.rs`, `publication_guard.rs`, `revision.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Src Concurrency composition boundary
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. Exercise the composition with the verified neighboring interfaces `conflict.rs`, `consistency.rs`, `fencing.rs`, `idempotency.rs`, `publication_guard.rs`, `revision.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
