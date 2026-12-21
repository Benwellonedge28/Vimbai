# Ownership

This file owns the migration / digital sources module surface contract for Multimodal `migration/digital_sources`. The planned target `src/migration/digital_sources/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1661.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1661 for `rust/crates/domains/multimodal/src/migration/digital_sources/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `documents.rs`, `exports.rs`, `legacy_screen.rs`, `spreadsheets.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts documents.rs, spreadsheets.rs, exports.rs, legacy_screen.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `documents.rs.md`, `exports.rs.md`, `legacy_screen.rs.md`, `spreadsheets.rs.md`.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
migration / digital sources module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / digital sources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for migration/digital_sources against its 4 named direct child contracts; omitting legacy_screen.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m06](../../../MULTIMODAL-ACCEPTANCE-173.md#m06).

Apply [M06](../../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
