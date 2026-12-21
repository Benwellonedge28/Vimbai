# Ownership

This file owns the security / threats module surface contract for Multimodal `security/threats`. The planned target `src/security/threats/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 2271.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:2271](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L2271).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. Expose only the mapped local interfaces: `compromised_providers.rs`, `embedded_instructions.rs`, `forged_media.rs`, `malicious_documents.rs`, `sensor_spoofing.rs`, `stream_flooding.rs`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: malicious_documents.rs, forged_media.rs, sensor_spoofing.rs, stream_flooding.rs, embedded_instructions.rs, compromised_providers.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `compromised_providers.rs.md`, `embedded_instructions.rs.md`, `forged_media.rs.md`, `malicious_documents.rs.md`, `sensor_spoofing.rs.md`, `stream_flooding.rs.md`.

# Integration

```text
authorized audience and redacted capture projection
   ↓
security / threats module surface
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible security / threats module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M05](../../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/security/threats declares all 6 direct contracts except compromised_providers.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m05`. This is design qualification only; execution and owner acceptance remain NotRun.
