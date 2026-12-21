# Ownership

This file owns the privacy module surface contract for Multimodal `privacy`. The planned target `src/privacy/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2305.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2305 for `rust/crates/domains/multimodal/src/privacy/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. Expose only the mapped local interfaces: `consent.rs`, `deletion.rs`, `disclosure.rs`, `legal_hold.rs`, `minimisation.rs`, `provider_egress.rs`, `purpose.rs`, `redaction.rs`, `retention.rs`, `sensitive_fields.rs`, `temporary_buffers.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces consent.rs, purpose.rs, minimisation.rs, sensitive_fields.rs, redaction.rs, retention.rs, temporary_buffers.rs, disclosure.rs, provider_egress.rs, deletion.rs, legal_hold.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `consent.rs.md`, `deletion.rs.md`, `disclosure.rs.md`, `legal_hold.rs.md`, `minimisation.rs.md`, `provider_egress.rs.md`, `purpose.rs.md`, `redaction.rs.md`, `retention.rs.md`, `sensitive_fields.rs.md`, `temporary_buffers.rs.md`.

# Integration

```text
authorized audience and redacted capture projection
   ↓
privacy module surface
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible privacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/privacy against its 11 declared direct children; omitting legal_hold.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m05](../../MULTIMODAL-ACCEPTANCE-173.md#m05).

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
