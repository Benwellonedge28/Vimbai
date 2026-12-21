# Ownership

This file owns the offline changes contract for Multimodal `collaboration`. The planned target `src/collaboration/offline_changes.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1987.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 1987 for `rust/crates/domains/multimodal/src/collaboration/offline_changes.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For offline changes, bind the collaboration record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: An offline-change record links the prior revision and proposed correction separately from its review status; offline metadata cannot apply an old approval to new content.

# Integration

```text
authorized revision edit or read acceptance
   ↓
offline changes
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible offline changes work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic correction from amount-label A to B references prior edition E1 and new edition E2. Keep both and show E2 as draft/unreviewed even while E1 has a review reference.

Case trace: [m04](../../MULTIMODAL-ACCEPTANCE-173.md#m04).

Apply [M04](../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
