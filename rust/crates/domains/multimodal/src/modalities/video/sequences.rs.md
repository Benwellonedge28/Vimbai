# Ownership

This file owns the sequences contract for Multimodal `modalities/video`. The planned target `src/modalities/video/sequences.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 618.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 618 for `rust/crates/domains/multimodal/src/modalities/video/sequences.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For sequences, bind the modalities / video record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Declared sequence coverage is independent of listed frame-reference count; gaps stay explicit.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
sequences
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible sequences work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic sequence manifest declares five positions but has opaque references for positions 1 and 3 only. Coverage stays incomplete and source recognition remains absent.

Case trace: [m01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
