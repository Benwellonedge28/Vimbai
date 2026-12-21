<!-- Data dependency resolution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the dependency resolution contract for Data `backup/restore`. The planned target `src/backup/restore/dependency_resolution.rs` appears in the pinned master at source line 559.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. For dependency resolution, carry backup / restore data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Data dependency resolution contract
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible dependency resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. Verify the dependency resolution result tracks its own scoped evidence; an unavailable owner result stays unresolved.
