# Ownership

This file owns the recognised intent contract for Multimodal `interaction/commands`. The planned target `src/interaction/commands/recognised_intent.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1814.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1814 for `rust/crates/domains/multimodal/src/interaction/commands/recognised_intent.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For recognised intent, reference original authorized source revision and stable coordinate or time span. Candidate output and uncertain coverage remain explicit until reviewed.

Reconciliation rule: Intent label metadata binds original revision and confidence kind but remains an observation, not an instruction or authority.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
recognised intent
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recognised intent work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two supplied intent labels attach to distinct source versions and carry no reviewed result. Preserve both and mark candidate unresolved.

Case trace: [m01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
