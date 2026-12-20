<!-- Domains/Multimodal schema upgrade contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the schema upgrade contract for Multimodal `compatibility`. The planned target `src/compatibility/schema_upgrade.rs` appears in the pinned master at source line 2433.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. For schema upgrade, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

# Integration

~~~text
durable capture checkpoint and scoped historical evidence
   ↓
Domains/Multimodal schema upgrade contract
   ↓
recoverable capture and verification review
~~~

# Scalability

No semantic limit is imposed on eligible schema upgrade work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Lose reply after durable owner application but before capture status update. Lookup original owner receipt and repair the capture reference without any duplicate financial posting. Verify the schema upgrade result tracks its own scoped evidence; an unavailable owner result stays unresolved.
