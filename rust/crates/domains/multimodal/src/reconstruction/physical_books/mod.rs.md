# Ownership

This file owns the reconstruction / physical books module surface contract for Multimodal `reconstruction/physical_books`. The planned target `src/reconstruction/physical_books/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1140.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:1140](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L1140).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. Expose only the mapped local interfaces: `curvature.rs`, `double_pages.rs`, `page_boundaries.rs`, `page_sequence.rs`, `page_turns.rs`, `spine_detection.rs`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: page_boundaries.rs, spine_detection.rs, curvature.rs, page_turns.rs, double_pages.rs, page_sequence.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `curvature.rs.md`, `double_pages.rs.md`, `page_boundaries.rs.md`, `page_sequence.rs.md`, `page_turns.rs.md`, `spine_detection.rs.md`.

# Integration

```text
authorized revision edit or read acceptance
   ↓
reconstruction / physical books module surface
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible reconstruction / physical books module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M04](../../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/reconstruction/physical_books declares all 6 direct contracts except page_sequence.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m04`. This is design qualification only; execution and owner acceptance remain NotRun.
