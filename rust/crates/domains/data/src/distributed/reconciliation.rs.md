<!-- Data reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation contract for Data `distributed`. The planned target `src/distributed/reconciliation.rs` appears in the pinned master at source line 628.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. For reconciliation, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport.

# Integration

~~~text
verified data snapshots and durable restore checkpoints
   ↓
Data reconciliation
   ↓
isolated restore and authorized activation owners
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged. Separately verify this reconciliation read model reports unavailable rather than making an unqualified owner result appear complete.
