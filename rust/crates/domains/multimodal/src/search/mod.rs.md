# Ownership

This file owns the search module surface contract for Multimodal `search`. The planned target `src/search/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1958.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:1958](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L1958).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. Expose only the mapped local interfaces: `authorised_results.rs`, `barcode.rs`, `document.rs`, `evidence.rs`, `image.rs`, `query.rs`, `similarity.rs`, `spatial.rs`, `speech.rs`, `temporal.rs`, `text.rs`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: query.rs, text.rs, image.rs, speech.rs, barcode.rs, document.rs, spatial.rs, temporal.rs, evidence.rs, similarity.rs, authorised_results.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `authorised_results.rs.md`, `barcode.rs.md`, `document.rs.md`, `evidence.rs.md`, `image.rs.md`, `query.rs.md`, `similarity.rs.md`, `spatial.rs.md`, `speech.rs.md`, `temporal.rs.md`, `text.rs.md`.

# Integration

```text
authorized audience and redacted capture projection
   ↓
search module surface
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible search module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/search declares all 11 direct contracts except authorised_results.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m05`. This is design qualification only; execution and owner acceptance remain NotRun.
