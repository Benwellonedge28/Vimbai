# Ownership

This file owns the synchronisation bridge contract for Multimodal `collaboration`. The planned target `src/collaboration/synchronisation_bridge.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1988.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 1988 for `rust/crates/domains/multimodal/src/collaboration/synchronisation_bridge.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For synchronisation bridge, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

Reconciliation rule: A synchronization bridge carries opaque proposed-change and original evidence references, not a posting or transport effect. An unresolved acknowledgement does not supersede the original revision.

# Integration

```text
authorized revision edit or read acceptance
   ↓
synchronisation bridge
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible synchronisation bridge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture bridge entry references old and corrected edition IDs; a returned transport status is present but no owner receipt. Preserve the correction as pending and do not report a committed financial effect.

Case trace: [m04](../../MULTIMODAL-ACCEPTANCE-173.md#m04).

Apply [M04](../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
