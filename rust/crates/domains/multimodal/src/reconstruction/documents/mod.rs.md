# Ownership

This file owns the reconstruction / documents module surface contract for Multimodal `reconstruction/documents`. The planned target `src/reconstruction/documents/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1132.

Exact repository placement verified against pinned master line 1132; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. Expose only the mapped local interfaces: `damaged_regions.rs`, `fragments.rs`, `missing_regions.rs`, `overlapping_pages.rs`, `page_order.rs`, `stitching.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose the six named fragment, stitching, page-order, missing-region, damaged-region and overlap descriptors for an inert draft; missing source pages remain explicit.

# Integration

```text
authorized revision edit or read acceptance
   ↓
reconstruction / documents module surface
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible reconstruction / documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two example paper handoff descriptors cite pages 1 and 3; retain the missing page indication rather than presenting a contiguous accepted document.

Apply [M04](../../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
