# Ownership

This file owns the planned `src/immutability/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Keep committed financial data append-only with corrections and tombstone lineage; no generic update API rewrites original facts.

No implementation file exists at this planned path at the baseline.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 1599 for `rust/crates/adapters/database/src/immutability/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Keep committed financial data append-only with corrections and tombstone lineage; no generic update API rewrites original facts. Bind authorized scope and the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Expose exactly the direct owner interfaces mutation_policy.rs, immutable_record_binding.rs, append_only_binding.rs, revisioned_record_binding.rs, mutation_guard.rs, deletion_guard.rs, correction_reference.rs, retention_authority_binding.rs, immutability_verification.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `append_only_binding.rs.md`, `correction_reference.rs.md`, `deletion_guard.rs.md`, `immutability_verification.rs.md`, `immutable_record_binding.rs.md`, `mutation_guard.rs.md`, `mutation_policy.rs.md`, `retention_authority_binding.rs.md`, `revisioned_record_binding.rs.md`.

# Integration

```text
Scoped stable mutation intent and provider outcome
   ↓
Database adapter immutability/mod
   ↓
Stable qualified mutation receipt
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `RevisionConflict, KnownAbort or OutcomeUnknown` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/immutability against its 9 declared direct children; omitting immutability_verification.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db110-02](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02).

Run [DB110-02](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02) plus positive/negative checks on the module rule: Keep committed financial data append-only with corrections and tombstone lineage; no generic update API rewrites original facts. Verify exact expected scope and effects. New behavior remains NotRun.
