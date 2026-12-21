# Ownership

This file owns the migration module surface contract for Multimodal `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1642.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 1642 for `rust/crates/domains/multimodal/src/migration/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `contracts.rs`, `digital_sources/`, `extraction_bridge.rs`, `handoff/`, `historical_extraction/`, `physical_books/`, `source_manifest.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces contracts.rs, source_manifest.rs, extraction_bridge.rs, physical_books/mod.rs, digital_sources/mod.rs, historical_extraction/mod.rs, handoff/mod.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `contracts.rs.md`, `digital_sources/mod.rs.md`, `extraction_bridge.rs.md`, `handoff/mod.rs.md`, `historical_extraction/mod.rs.md`, `physical_books/mod.rs.md`, `source_manifest.rs.md`.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
migration module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/migration against its 7 declared direct children; omitting handoff/mod.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m06](../../MULTIMODAL-ACCEPTANCE-173.md#m06).

Apply [M06](../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
