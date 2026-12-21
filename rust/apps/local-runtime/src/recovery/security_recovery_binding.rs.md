<!-- Local-Runtime security recovery binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the security recovery binding contract for Local Runtime `recovery`. The planned target `src/recovery/security_recovery_binding.rs` appears in the pinned master at source line 1497.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. For security recovery binding, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority.

# Integration

~~~text
verified archive, scoped command and durable owner references
   ↓
Local-Runtime security recovery binding
   ↓
isolated restore and separately approved writer activation
~~~

# Scalability

No semantic limit is imposed on eligible security recovery binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Power dies after an owner commit but before UI reply. Restart resolves original receipt once; another restored device cannot become writer without fresh approval. Separately verify this security recovery binding read model reports unavailable rather than making an unqualified owner result appear complete.
