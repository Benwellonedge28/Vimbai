# Ownership

This file owns the compatibility contract for Multimodal `capabilities`. The planned target `src/capabilities/compatibility.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 525.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:525](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L525).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

**File-specific invariant:** A capability-compatibility descriptor records declared provider interface edition and original input-kind contract separately from qualification and observed result. Prior compatibility evidence does not select a new provider or establish current authority.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
compatibility
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two inert document-format capability entries declare the same format label but different editions; one has missing compatibility evidence. Preserve original references and unresolved capability, with no provider contact or recognized fields.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m01`. This is design qualification only; execution and owner acceptance remain NotRun.
