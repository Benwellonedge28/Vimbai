# Ownership

This file owns the trust module surface contract for Reference Data `trust`. The planned target `src/trust/mod.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1015.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:1015](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L1015).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. Expose the mapped local interfaces: `freshness.rs`, `integrity_evidence.rs`, `issuer_reference.rs`, `provider_trust.rs`, `revocation.rs`, `signature_reference.rs`, `source_trust.rs`, `trust_evidence.rs`, `verification_contract.rs`. Importing the module performs no cache population, authoritative write or reference activation.

**File-specific invariant:** Trust facade declares exact local source, issuer, freshness, integrity and independent verification-reference interfaces. Missing required evidence leaves release staged and import itself performs no verification or activation. Direct owner-local child contracts: `freshness.rs.md`, `integrity_evidence.rs.md`, `issuer_reference.rs.md`, `provider_trust.rs.md`, `revocation.rs.md`, `signature_reference.rs.md`, `source_trust.rs.md`, `trust_evidence.rs.md`, `verification_contract.rs.md`.

# Integration

```text
approved dataset change and current versioned governance decisions
   ↓
trust module surface
   ↓
publication and qualified reader admission
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible trust module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R03](../../REFERENCE-DATA-ACCEPTANCE-170.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy release has source reference and Valid provenance observation, but another required owner report NotRun. Facade preserves incomplete trust status and previous active release unchanged.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r03`. This is design qualification only; execution and owner acceptance remain NotRun.
