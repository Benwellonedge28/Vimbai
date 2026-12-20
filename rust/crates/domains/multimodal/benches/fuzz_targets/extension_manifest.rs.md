<!-- Extension Manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the extension manifest contract for Multimodal `benches/fuzz_targets`. The pinned owner design declares `benches/fuzz_targets/extension_manifest.rs` at line 2666.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Use isolated synthetic extension manifest fixtures and compare exact typed values, scope and completeness. Malformed fixtures check defensive rejection only; never call real providers or exercise a live target.

# Integration

~~~text
durable capture checkpoint and scoped historical evidence
   ↓
Extension Manifest
   ↓
recoverable capture and verification review
~~~

# Scalability

No semantic limit is imposed on eligible extension manifest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose reply after durable owner application but before capture status update. Lookup original owner receipt and repair the capture reference without any duplicate financial posting. For the extension manifest boundary, assert the named invariant without changing owner state; record missing coverage separately.
