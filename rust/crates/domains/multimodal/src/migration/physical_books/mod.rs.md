# Ownership

This file owns the migration / physical books module surface contract for Multimodal `migration/physical_books`. The planned target `src/migration/physical_books/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1647.

Exact repository placement verified against pinned master line 1647; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `carried_forward.rs`, `checkpoints.rs`, `cross_page_tables.rs`, `discovery.rs`, `duplicate_pages.rs`, `handwritten_entries.rs`, `ledger_columns.rs`, `missing_pages.rs`, `page_numbering.rs`, `page_tracking.rs`, `page_turn_detection.rs`, `scanning_session.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose the twelve named paper-book migration descriptors as inert observations; a page catalogue does not establish completeness, application, or a ledger effect.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
migration / physical books module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / physical books module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A mock paper volume references pages 4 and 6, with page 5 marked unknown; preserve the missing-page state and provisional entry labels without starting a scan.

Apply [M06](../../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
