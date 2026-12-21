# Ownership

This file owns the priorities contract for Multimodal `streaming/scheduling`. The planned target `src/streaming/scheduling/priorities.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 711.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 711 for `rust/crates/domains/multimodal/src/streaming/scheduling/priorities.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For priorities, bind the streaming / scheduling record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Priority metadata is independent of original evidence ordering; changing labels cannot reorder the canonical manifest.

# Integration

```text
authorized original media and declared type
   ↓
priorities
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible priorities work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A range manifest R1,R2,R3 declares R2 absent; an advisory priority update moves R3 ahead of R1 in a work view but the manifest remains R1,R2,R3 with R2 missing.

Case trace: [m02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02).

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
