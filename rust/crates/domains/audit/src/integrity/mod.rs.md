# Ownership

This file owns the integrity module surface contract within Audit `integrity`. Planned target `src/integrity/mod.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 1574.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:1574](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1574).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Expose only the mapped child interfaces from this root: `assessment/`, `canonical_evidence_contract.rs`, `checkpoints/`, `digest_reference.rs`, `integrity_context.rs`, `integrity_manifest.rs`, `integrity_policy.rs`, `predecessor_reference.rs`, `sequence_contract.rs`, `signature_reference.rs`, `stream_identity.rs`. Importing them does not create an engagement or grant authority.

**File-specific invariant:** The integrity facade only exposes the exact owner-master children (integrity_context, integrity_policy, canonical_evidence_contract, digest_reference, signature_reference, sequence_contract, predecessor_reference, stream_identity, integrity_manifest, checkpoints, assessment); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `assessment/mod.rs.md`, `canonical_evidence_contract.rs.md`, `checkpoints/mod.rs.md`, `digest_reference.rs.md`, `integrity_context.rs.md`, `integrity_manifest.rs.md`, `integrity_policy.rs.md`, `predecessor_reference.rs.md`, `sequence_contract.rs.md`, `signature_reference.rs.md`, `stream_identity.rs.md`.

# Integration

```text
canonical audited evidence and approved verification providers
   ↓
integrity module surface
   ↓
independent verification report
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible integrity module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ProviderUnavailable`, `MissingCheckpoint`, `CoverageGap`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [J](../../AUDIT-ACCEPTANCE-150.md#j) and check the integrity module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated integrity contract fixture, enumerate exactly 11 direct child contracts (integrity_context, integrity_policy, canonical_evidence_contract, digest_reference, signature_reference, sequence_contract, predecessor_reference, stream_identity, integrity_manifest, checkpoints, assessment); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
