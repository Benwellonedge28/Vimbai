# Ownership

This file owns the privacy filter contract for Multimodal `observability`. The planned target `src/observability/privacy_filter.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2538.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2538 for `rust/crates/domains/multimodal/src/observability/privacy_filter.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. For privacy filter, use current scope and established security-owner interfaces. Do not disclose unauthorized source content or metadata; no new cryptographic primitives and no elevation from input.

Reconciliation rule: Diagnostic summary metadata retains only permitted opaque status and reference classes, never unrelated source contents or proof of disclosure.

# Integration

```text
authorized audience and redacted capture projection
   ↓
privacy filter
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible privacy filter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert diagnostic result has withheld source label and a permitted generic outcome code; projection contains only the code, with no source presence, title or payload.

Case trace: [m05](../../MULTIMODAL-ACCEPTANCE-173.md#m05).

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
