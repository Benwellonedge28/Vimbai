<!-- Data distributed query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed query contract for Data `distributed`. The planned target `src/distributed/distributed_query.rs` appears in the pinned master at source line 624.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. For distributed query, distinguish not-run, incomplete, verified empty and observed result. Pin original inputs and disclose only authorized evidence.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Data distributed query contract
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible distributed query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. Verify the distributed query result tracks its own scoped evidence; an unavailable owner result stays unresolved.
