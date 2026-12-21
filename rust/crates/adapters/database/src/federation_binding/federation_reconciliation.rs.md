# Ownership

This file owns the planned `src/federation_binding/federation_reconciliation.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Compare exact external/local references, values and acknowledged cut; any disagreement remains explicit without rewriting another deployment.

No implementation file exists at this planned path at the baseline.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2558; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Compare exact external/local references, values and acknowledged cut; any disagreement remains explicit without rewriting another deployment. Bind authorized scope and the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Reconciliation observation compares exact supplied reference sets and expected cuts without creating external execution.

# Integration

```text
Approved external scope, origin and exchange request
   ↓
Database adapter federation_binding/federation_reconciliation
   ↓
Isolated remote reference or reconciliation result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnknownLineage, ScopeMismatch or ExchangeNotPermitted` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Source manifest records A and B while local observed manifest has A and C; record two specific differences, not qualified by equal count.

Run [DB110-05](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-05) plus positive/negative checks on the module rule: Compare exact external/local references, values and acknowledged cut; any disagreement remains explicit without rewriting another deployment. Verify exact expected scope and effects. New behavior remains NotRun.
