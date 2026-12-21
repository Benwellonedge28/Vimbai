# Ownership

This file owns the security module surface contract for Reference Data `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2015.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:2015](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L2015).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Expose the mapped local interfaces: `approval_evidence.rs`, `archive_safety.rs`, `downgrade_protection.rs`, `malicious_payload.rs`, `manifest_validation.rs`, `package_integrity.rs`, `parser_safety.rs`, `quarantine_contract.rs`, `replay_protection.rs`, `resource_exhaustion.rs`, `scope_isolation.rs`, `source_authenticity.rs`, `threat_model.rs`, `verification.rs`. Importing the module performs no cache population, authoritative write or reference activation.

**File-specific invariant:** Reference-data security facade declares local verification, provenance and guard interfaces, with independent owner evidence required before any dataset publication. No verification or action is performed by import. Direct owner-local child contracts: `approval_evidence.rs.md`, `archive_safety.rs.md`, `downgrade_protection.rs.md`, `malicious_payload.rs.md`, `manifest_validation.rs.md`, `package_integrity.rs.md`, `parser_safety.rs.md`, `quarantine_contract.rs.md`, `replay_protection.rs.md`, `resource_exhaustion.rs.md`, `scope_isolation.rs.md`, `source_authenticity.rs.md`, `threat_model.rs.md`, `verification.rs.md`.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
security module surface
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R07](../../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture staged dataset has valid archive observation but incomplete provenance and content qualification. Catalogue presents staged/incomplete, active dataset remains unchanged.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r07`. This is design qualification only; execution and owner acceptance remain NotRun.
