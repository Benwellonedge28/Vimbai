# Ownership

This file owns the planned `src/retention/authorised_purge.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Require approved exact-generation purge and live hold/dependency checks; do not remove immutable ledger originals through generic cleanup.

No implementation file exists at this planned path at the baseline.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 3020 for `rust/crates/adapters/database/src/retention/authorised_purge.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Require approved exact-generation purge and live hold/dependency checks; do not remove immutable ledger originals through generic cleanup. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: A purge-report descriptor separates selected generation, external disposition/hold records and independently confirmed disposal outcome. A label alone cannot remove original commitment metadata.

# Integration

```text
Authoritative disposition and hold evidence
   ↓
Database adapter retention/authorised_purge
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

File-specific proposed acceptance (NotRun): An inert purge report has selected generation G but unresolved hold reference. Keep pending/withheld and preserve original metadata; no actual deletion or legal determination.

Case trace: [db110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10).

Run [DB110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10) plus positive/negative checks on the module rule: Require approved exact-generation purge and live hold/dependency checks; do not remove immutable ledger originals through generic cleanup. Verify exact expected scope and effects. New behavior remains NotRun.
