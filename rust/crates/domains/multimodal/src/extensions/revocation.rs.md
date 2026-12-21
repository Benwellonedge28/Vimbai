# Ownership

This file owns the revocation contract for Multimodal `extensions`. The planned target `src/extensions/revocation.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2061.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2061 for `rust/crates/domains/multimodal/src/extensions/revocation.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For revocation, bind the extensions record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Revocation record metadata identifies a withdrawn extension edition and observed reference independently of actual provider execution or entitlement.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
revocation
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible revocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A supplied catalogue revocation marker for E1 leaves E2 declaration distinct; do not derive invocation or permission for either.

Case trace: [m01](../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
