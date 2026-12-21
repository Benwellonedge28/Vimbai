# Ownership

This file owns the correction module surface contract for Multimodal `correction`. The planned target `src/correction/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1506.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 1506 for `rust/crates/domains/multimodal/src/correction/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. Expose only the mapped local interfaces: `application.rs`, `concurrency.rs`, `conflict_detection.rs`, `feedback.rs`, `history.rs`, `learning/`, `request.rs`, `revisions.rs`, `validation.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces request.rs, validation.rs, application.rs, revisions.rs, history.rs, feedback.rs, conflict_detection.rs, concurrency.rs, learning/mod.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `application.rs.md`, `concurrency.rs.md`, `conflict_detection.rs.md`, `feedback.rs.md`, `history.rs.md`, `learning/mod.rs.md`, `request.rs.md`, `revisions.rs.md`, `validation.rs.md`.

# Integration

```text
authorized revision edit or read acceptance
   ↓
correction module surface
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible correction module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/correction against its 9 declared direct children; omitting learning/mod.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m04](../../MULTIMODAL-ACCEPTANCE-173.md#m04).

Apply [M04](../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
