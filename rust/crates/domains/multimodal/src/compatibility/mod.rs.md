<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deprecation.rs`, `legacy_capture.rs`, `legacy_corrections.rs`, `legacy_inbox.rs`, `legacy_input_kinds.rs`, `legacy_states.rs`, `legacy_tasks.rs`, `schema_upgrade.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2425.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `deprecation.rs`, `legacy_capture.rs`, `legacy_corrections.rs`, `legacy_inbox.rs`, `legacy_input_kinds.rs`, `legacy_payloads.rs`, `legacy_states.rs`, `legacy_tasks.rs`, `schema_upgrade.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `deprecation.rs`, `legacy_capture.rs`, `legacy_corrections.rs`, `legacy_inbox.rs`, `legacy_input_kinds.rs`, `legacy_states.rs`, `legacy_tasks.rs`, `schema_upgrade.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
durable capture checkpoint and scoped historical evidence
   ↓
Src Compatibility interface composition
   ↓
recoverable capture and verification review
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose reply after durable owner application but before capture status update. Lookup original owner receipt and repair the capture reference without any duplicate financial posting. For this module, compare closure over `deprecation.rs`, `legacy_capture.rs`, `legacy_corrections.rs`, `legacy_inbox.rs`, `legacy_input_kinds.rs`, `legacy_states.rs`, `legacy_tasks.rs`, `schema_upgrade.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
