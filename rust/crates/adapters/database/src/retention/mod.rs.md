# Ownership

This file owns the planned `src/retention/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Persist and enforce approved disposition while leaving legal rules to their accountable owner.

No implementation file exists at this planned path at the baseline.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 3012 for `rust/crates/adapters/database/src/retention/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Persist and enforce approved disposition while leaving legal rules to their accountable owner. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Expose exactly the direct owner interfaces retention_policy_reference.rs, retention_scope.rs, retention_eligibility.rs, legal_hold_reference.rs, protected_record_guard.rs, archival_binding.rs, tombstone_retention.rs, authorised_purge.rs, purge_receipt.rs, retention_verification.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `archival_binding.rs.md`, `authorised_purge.rs.md`, `legal_hold_reference.rs.md`, `protected_record_guard.rs.md`, `purge_receipt.rs.md`, `retention_eligibility.rs.md`, `retention_policy_reference.rs.md`, `retention_scope.rs.md`, `retention_verification.rs.md`, `tombstone_retention.rs.md`.

# Integration

```text
Authoritative disposition and hold evidence
   ↓
Database adapter retention/mod
   ↓
Qualified policy-bound receipt or blocker
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `LegalHold, IncompleteCoverage or UnapprovedDisclosure` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/retention against its 10 declared direct children; omitting retention_verification.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10).

Run [DB110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10) plus positive/negative checks on the module rule: Persist and enforce approved disposition while leaving legal rules to their accountable owner. Verify exact expected scope and effects. New behavior remains NotRun.
