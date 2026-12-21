# Ownership

This file owns the jurisdictions contract for Multimodal `extensions/kinds`. The planned target `src/extensions/kinds/jurisdictions.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 2068.

Exact repository placement verified against pinned master line 2068; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For jurisdictions, bind the extensions / kinds record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Preserve a supplied jurisdiction catalogue reference and its edition independently of descriptive labels; membership alone does not establish local law or an applicable requirement.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
jurisdictions
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible jurisdictions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic region tags share a translated name but cite different catalogue editions; preserve both references without inferring applicability.

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
