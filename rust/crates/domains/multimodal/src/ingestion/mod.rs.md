# Ownership

This file owns the ingestion module surface contract for Multimodal `ingestion`. The planned target `src/ingestion/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 649.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 649 for `rust/crates/domains/multimodal/src/ingestion/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `admission.rs`, `batch/`, `deduplication.rs`, `dispatcher.rs`, `distributed/`, `idempotency.rs`, `offline/`, `realtime/`, `validation.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces dispatcher.rs, admission.rs, validation.rs, deduplication.rs, idempotency.rs, realtime/mod.rs, batch/mod.rs, offline/mod.rs, distributed/mod.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `admission.rs.md`, `batch/mod.rs.md`, `deduplication.rs.md`, `dispatcher.rs.md`, `distributed/mod.rs.md`, `idempotency.rs.md`, `offline/mod.rs.md`, `realtime/mod.rs.md`, `validation.rs.md`.

# Integration

```text
authorized original media and declared type
   ↓
ingestion module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible ingestion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/ingestion against its 9 declared direct children; omitting distributed/mod.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m02](../../MULTIMODAL-ACCEPTANCE-173.md#m02).

Apply [M02](../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
