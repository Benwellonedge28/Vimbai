# Ownership

This file owns the changes contract for Multimodal `streaming/incremental`. The planned target `src/streaming/incremental/changes.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 739.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 739 for `rust/crates/domains/multimodal/src/streaming/incremental/changes.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For changes, bind the streaming / incremental record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Revision metadata records which opaque evidence ranges are changed; unchanged-range labels require a prior version and never establish coverage by themselves.

# Integration

```text
authorized original media and declared type
   ↓
changes
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible changes work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A new revision labels range R2 changed and carries no reference for R3. The output lists R2 as changed and R3 as unresolved; it does not qualify a complete derivative.

Case trace: [m02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02).

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
