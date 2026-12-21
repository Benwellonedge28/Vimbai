# Ownership

This file owns the compatibility contract for Multimodal `extensions`. The planned target `src/extensions/compatibility.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2058.

Exact repository placement verified against pinned master line 2058; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

Reconciliation rule: A declared extension edition and its catalogue compatibility result are distinct; preserve the version of the compatibility declaration and never infer runtime enablement from its presence.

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

File-specific proposed acceptance (NotRun): Two inert catalogue editions share a title but differ in declared interface edition; retain both compatibility descriptions without enabling either.

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
