# Ownership

This file owns the security contract for Multimodal `contracts`. The planned target `src/contracts/security.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 482.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 482 for `rust/crates/domains/multimodal/src/contracts/security.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For security, bind the contracts record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Security-facing contract descriptors reference an external decision record without deriving approval from capture status or caller declarations.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
security
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible security work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert received document has a security-decision reference absent; another has a non-authoritative label only. Neither gains verified authority or recognition; preserve both input statuses.

Case trace: [m01](../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
