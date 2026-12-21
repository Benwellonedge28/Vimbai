# Ownership

This file owns the orientation contract for Multimodal `preprocessing/documents`. The planned target `src/preprocessing/documents/orientation.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1116.


Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1116; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For orientation, bind the preprocessing / documents record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A page orientation candidate retains the raw coordinate frame and original page revision; rotation never rewrites source evidence.

# Integration

```text
authorized original media and declared type
   ↓
orientation
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible orientation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): For a receipt page P1 stored with rotation hint 90, present a derived upright P1 with source revision R1 unchanged and a separate orientation candidate.

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
