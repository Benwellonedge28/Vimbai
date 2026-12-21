# Ownership

This file owns the interruptions contract for Multimodal `interaction/duplex`. The planned target `src/interaction/duplex/interruptions.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1821.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1821 for `rust/crates/domains/multimodal/src/interaction/duplex/interruptions.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For interruptions, bind the interaction / duplex record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Interruption record refers to the affected presentation leg and original context separately from received evidence state.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
interruptions
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible interruptions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic output-hint record is interrupted while an input document remains Received. The input receipt stays present and no recognized fields or new source effects are produced.

Case trace: [m01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
