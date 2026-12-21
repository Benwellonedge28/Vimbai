# Ownership

This file owns the signature metadata contract for Wire `security_binding/signatures`. The planned target `src/security_binding/signatures/signature_metadata.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1769.

Exact owning design pin: [rust/crates/adapters/wire/WIRE-DESIGN.md:1769](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/wire/WIRE-DESIGN.md#L1769).

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. For signature metadata, use current scope and established security-owner interfaces. Do not disclose unauthorized source content or metadata; no new cryptographic primitives and no elevation from input.

**File-specific invariant:** Signature metadata representation retains provided signer-reference label, artifact edition and evidence grade, without implying identity verification or ownership.

# Integration

```text
qualified extraction references, presentation rules and destination policy
   ↓
signature metadata
   ↓
authorized Review and reporting readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible signature metadata work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W05](../../../WIRE-ACCEPTANCE-173.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy metadata descriptions share a sample display label but refer to E1 and E2; round-trip retains unique edition and supplied grade Unknown, without identifying or authenticating anyone.

Original acceptance trace: `rust/crates/adapters/wire/WIRE-ACCEPTANCE-173.md#w05`. This is design qualification only; execution and owner acceptance remain NotRun.
