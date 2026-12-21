# Ownership

This file owns the temporary buffers contract for Multimodal `privacy`. The planned target `src/privacy/temporary_buffers.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2312.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2312 for `rust/crates/domains/multimodal/src/privacy/temporary_buffers.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. For temporary buffers, bind the privacy record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Temporary resource catalogue metadata preserves scoped lease identity and availability/cleanup outcome without retaining source content or disclosing buffer presence.

# Integration

```text
authorized audience and redacted capture projection
   ↓
temporary buffers
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible temporary buffers work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert buffer record has expired lease and unknown cleanup outcome. Only permitted aggregate status is retained; no title, frame, bytes or actual cleanup operation.

Case trace: [m05](../../MULTIMODAL-ACCEPTANCE-173.md#m05).

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
